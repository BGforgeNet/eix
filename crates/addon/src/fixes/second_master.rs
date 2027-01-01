//! The alternate multiplayer master receives an extended copy of an announcement and can supply the server list.
#![expect(
    unsafe_code,
    reason = "reads the game's live master endpoints and calls the game socket driver"
)]

use std::ffi::{c_char, c_void};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, ToSocketAddrs};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::net::{self, SendBuffer, V4Address};
use eix_engine::hook::{self, Context, Mode};
use eix_sites as sites;

use crate::groups::{BuildError, Labelled};
use crate::log;
use crate::setup::Setup;

const MASTER_PORT: u16 = 28004;
const RETRY_DELAY: Duration = Duration::from_secs(10);
const PRIMARY_PROBE_LIMIT: Duration = Duration::from_secs(1);

static SECOND_MASTER: OnceLock<String> = OnceLock::new();
static ADDRESS: OnceLock<V4Address> = OnceLock::new();
static LOOKUP: Mutex<Option<Lookup>> = Mutex::new(None);

struct Lookup {
    started: Instant,
    task: Option<JoinHandle<Option<Ipv4Addr>>>,
}

fn alternate() -> Option<V4Address> {
    if let Some(address) = ADDRESS.get() {
        return Some(*address);
    }

    let name = SECOND_MASTER.get()?;
    if let Ok(ip) = name.parse::<Ipv4Addr>() {
        let address = V4Address::new(ip.octets(), MASTER_PORT);
        return Some(*ADDRESS.get_or_init(|| address));
    }

    let mut lookup = LOOKUP.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(lookup) = lookup.as_mut() {
        if lookup.task.as_ref().is_some_and(JoinHandle::is_finished)
            && let Some(task) = lookup.task.take()
        {
            match task.join() {
                Ok(Some(ip)) => {
                    let address = V4Address::new(ip.octets(), MASTER_PORT);
                    return Some(*ADDRESS.get_or_init(|| address));
                }
                Ok(None) => {}
                Err(_) => log::warn("master", "alternate master DNS lookup failed", name),
            }
        }
        if lookup.task.is_some() || lookup.started.elapsed() < RETRY_DELAY {
            return None;
        }
    }

    let task = thread::Builder::new()
        .name("EIx master DNS".to_owned())
        .spawn(move || {
            (name.as_str(), MASTER_PORT)
                .to_socket_addrs()
                .ok()?
                .find_map(|address| match address {
                    SocketAddr::V4(address) => Some(*address.ip()),
                    SocketAddr::V6(_) => None,
                })
        });
    *lookup = Some(Lookup {
        started: Instant::now(),
        task: match task {
            Ok(task) => Some(task),
            Err(error) => {
                log::warn(
                    "master",
                    "alternate master DNS thread failed",
                    &error.to_string(),
                );
                None
            }
        },
    });
    None
}

pub(super) fn off(setup: &Setup) -> Option<String> {
    if setup.options.eix.second_master.is_empty() {
        return Some("[EIPlugin] SecondMaster is empty".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "thiscall" fn list_address(address: &mut V4Address, name: *const c_char, port: u32) -> u8 {
    type Parse = unsafe extern "thiscall" fn(&mut V4Address, *const c_char, u32) -> u8;
    // SAFETY: NetAddress::Parse takes its own address object, the name and the port, and returns a Boolean in AL.
    let parse = unsafe { hook::as_fn::<Parse>(sites::NET_ADDRESS_PARSE) };
    // SAFETY: the lobby passes its initialized stack address, terminated hostname and the port on the game thread.
    let parsed = unsafe { parse(address, name, port) };
    let Some(secondary) = alternate() else {
        return parsed;
    };
    if address.same_endpoint(&secondary) {
        return parsed;
    }
    let primary = SocketAddr::V4(SocketAddrV4::new(
        Ipv4Addr::from(address.ip),
        u16::from_be_bytes(address.port),
    ));
    if parsed != 0 && TcpStream::connect_timeout(&primary, PRIMARY_PROBE_LIMIT).is_ok() {
        return parsed;
    }
    *address = secondary;
    1
}

extern "C" fn announce(_: usize, ctx: &mut Context) {
    let Some(secondary) = alternate() else {
        return;
    };
    let Some(primary) = ctx.stack_word(0) else {
        return;
    };
    let Some(packet) = ctx.stack_word(1) else {
        return;
    };
    // SAFETY: this is the address passed by AnnounceToMaster to the game socket on the stack.
    let primary = unsafe { &*(primary as *const V4Address) };
    if primary.same_endpoint(&secondary) {
        return;
    }
    // SAFETY: AnnounceToMaster provides the live socket in ECX, the outgoing buffer on the stack
    // and the live server and bindings in EBX. This hook runs on the game's thread.
    unsafe {
        net::send_second_master_announcement(
            ctx.ecx as *mut c_void,
            packet as *const SendBuffer,
            ctx.ebx as *const c_void,
            &secondary,
        )
    };
}

extern "C" fn master_reply(_: usize, ctx: &mut Context) {
    if ctx.eflags & (1 << 6) == 0 {
        ctx.resume = sites::SERVER_SESSION_ON_MASTER_IMPL__41;
        let Some(secondary) = ADDRESS.get() else {
            return;
        };
        let Some(source) = ctx.stack_word(3) else {
            return;
        };
        // SAFETY: OnMasterImpl's first argument is the initialized address provided by the receiving socket.
        let source = unsafe { &*(source as *const V4Address) };
        if !source.same_endpoint(secondary) {
            return;
        }
        ctx.resume = sites::SERVER_SESSION_ON_MASTER_IMPL__17.offset(6);
    }
    // Reproduce the load after the replaced branch.
    ctx.eax = ctx.stack_word(4).unwrap_or(ctx.eax);
}

pub(super) fn build(setup: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (list, _) = hook::redirect_call(
        sites::C_MP_CONNECT_SCREEN_MASTER_REQUEST__68,
        [0xE8, 0x03, 0x33, 0xE2, 0xFF],
        list_address as *const () as usize,
    )?;
    let writes = vec![
        Labelled {
            label: "SecondMaster choose list endpoint".to_owned(),
            write: list,
        },
        Labelled {
            label: "SecondMaster mirror public announcements".to_owned(),
            write: hook::context_hook(
                sites::SERVER_SESSION_ANNOUNCE_TO_MASTER__1CA,
                &[0xE8, 0xB1, 0x5F, 0x02, 0],
                Mode::After,
                announce,
                0,
            )?,
        },
        Labelled {
            label: "SecondMaster recognize configured replies".to_owned(),
            write: hook::context_hook(
                sites::SERVER_SESSION_ON_MASTER_IMPL__17,
                &[0x75, 0x28, 0x8B, 0x44, 0x24, 0x10],
                Mode::Drop,
                master_reply,
                0,
            )?,
        },
    ];
    if !setup.options.eix.second_master.is_empty()
        && SECOND_MASTER
            .set(setup.options.eix.second_master.clone())
            .is_ok()
    {
        // Start DNS before a player opens the lobby or publishes a room.
        alternate();
    }
    Ok(writes)
}
