//! Guest script variable writes on the reliable player connection.
#![expect(
    unsafe_code,
    reason = "reads the game's packet stream and calls its player messaging functions"
)]
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::OnceLock;

use eix_core::ei_plugin::{
    AsiFile, GUEST_SYNC_EVENT_PREFIX, GUEST_SYNC_MAX_VARIABLES, GUEST_SYNC_NAME_MAX,
    guest_sync_name,
};
use eix_engine::game::player::{
    NamedFloatTable, PlayerClient, PlayerServer, SERVER_MESSAGE_STREAM,
};
use eix_engine::game::stream;
use eix_engine::hook::{self, Context, Mode};
use eix_sites as sites;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

const VARIABLE: u8 = 0x0A;
const LEGACY_SERVER_VARIABLE: u8 = 0x10;
const SET: u8 = 1;

static ALLOWED: OnceLock<Vec<String>> = OnceLock::new();

thread_local! {
    static SERVER_CAPABILITIES: RefCell<BTreeSet<Vec<u8>>> = const { RefCell::new(BTreeSet::new()) };
}

pub(super) fn off(setup: &Setup) -> Option<String> {
    match setup.ei_plugin {
        AsiFile::Other => None,
        // The addon mode disables the supported ASI's duplicate script commands.
        AsiFile::Supported if crate::groups::applied_write(sites::TEXT_73AF10).is_some() => None,
        AsiFile::Supported | AsiFile::Unsupported => {
            Some("external EI_Plugin owns script commands".to_owned())
        }
    }
}

fn allowed(name: &[u8]) -> bool {
    ALLOWED
        .get()
        .is_some_and(|names| names.iter().any(|entry| entry.as_bytes() == name))
}

/// The advertisement a host sends alongside its write of a guest-writable variable.
pub(crate) fn capability(name: &CStr) -> Option<CString> {
    if !allowed(name.to_bytes())
        || crate::groups::applied_write(sites::C_PLAYER_SERVER_RECEIVE_MESSAGES__100).is_none()
    {
        return None;
    }
    CString::new([GUEST_SYNC_EVENT_PREFIX, name.to_bytes()].concat()).ok()
}

/// Sends a write only when this server advertised the variable on the live guest connection.
///
/// # Safety
/// `client` must be the live guest player connection on the game's thread.
pub(crate) unsafe fn send(client: *mut PlayerClient, name: &CStr, value: f32) -> bool {
    let name = name.to_bytes();
    if !guest_sync_name(name)
        || !value.is_finite()
        || !SERVER_CAPABILITIES.with_borrow(|names| names.contains(name))
    {
        return false;
    }
    let Ok(len) = u16::try_from(name.len()) else {
        return false;
    };
    let message = [
        &[VARIABLE, SET],
        &value.to_le_bytes()[..],
        &len.to_le_bytes(),
        name,
    ]
    .concat();
    // SAFETY: the caller guarantees the live connection and thread, and the message outlives the send.
    unsafe { PlayerClient::send_message(client, &message) };
    true
}

extern "C" fn reset_capabilities(_: usize, _: &mut Context) {
    SERVER_CAPABILITIES.with_borrow_mut(BTreeSet::clear);
}

extern "thiscall" fn accept_capability(interface: *mut c_void, name: *const c_char) {
    // SAFETY: OnStringEvent has already read a CString and passes its terminated characters.
    let text = unsafe { CStr::from_ptr(name) }.to_bytes();
    if let Some(name) = text.strip_prefix(GUEST_SYNC_EVENT_PREFIX)
        && guest_sync_name(name)
    {
        SERVER_CAPABILITIES.with_borrow_mut(|names| {
            if names.len() < GUEST_SYNC_MAX_VARIABLES {
                names.insert(name.to_vec());
            }
        });
        return;
    }
    // SAFETY: OnStringEvent forwards ordinary events to this thiscall.
    let on_event = unsafe {
        hook::as_fn::<unsafe extern "thiscall" fn(*mut c_void, *const c_char)>(
            sites::C_INTERFACE_3D_ON_STRING_EVENT,
        )
    };
    // SAFETY: the original site supplies the live interface and the event's still-live CString.
    unsafe { on_event(interface, name) };
}

fn read_variable(mut read: impl FnMut(&mut [u8]) -> bool) -> Option<(CString, f32)> {
    let mut header = [0; 7];
    if !read(&mut header) {
        return None;
    }
    let [kind, a, b, c, d, low, high] = header;
    let value = f32::from_le_bytes([a, b, c, d]);
    let len = usize::from(u16::from_le_bytes([low, high]));
    if kind != SET || !value.is_finite() || !(1..=GUEST_SYNC_NAME_MAX).contains(&len) {
        return None;
    }
    let mut bytes = [0; GUEST_SYNC_NAME_MAX];
    let name = bytes.get_mut(..len)?;
    if !read(name) || !guest_sync_name(name) {
        return None;
    }
    Some((CString::new(name.to_vec()).ok()?, value))
}

extern "C" fn receive_variable(_: usize, ctx: &mut Context) {
    if ctx.ecx.to_le_bytes().first() != Some(&VARIABLE) {
        return;
    }
    let Some((name, value)) = read_variable(|bytes| {
        // SAFETY: this hook runs inside the server's logged-in player dispatch loop, with its input stream open.
        unsafe { stream::read_exact(SERVER_MESSAGE_STREAM.as_ptr(), bytes) }
    }) else {
        ctx.resume = sites::C_PLAYER_SERVER_RECEIVE_MESSAGES__19C;
        return;
    };
    if allowed(name.to_bytes()) {
        // SAFETY: ReceiveMessages places the actual sender's live CPlayerServer in ESI. The packet supplies no
        // player number. The connection and validated name stay live through this call.
        unsafe { PlayerServer::set_variable(ctx.esi as *mut PlayerServer, &name, value) };
    }
    ctx.resume = sites::C_PLAYER_SERVER_RECEIVE_MESSAGES__128;
}

extern "C" fn receive_legacy_server_variable(_: usize, ctx: &mut Context) {
    if ctx.ecx.to_le_bytes().first() != Some(&LEGACY_SERVER_VARIABLE) {
        return;
    }
    ctx.resume = sites::C_PLAYER_CLIENT_DISPATCH_MESSAGES__8A;
    let client = ctx.esi as *mut PlayerClient;
    // SAFETY: DispatchMessages keeps its live client in ESI while reading the server's stream.
    let player = unsafe { (*client).player };
    if player.is_null() {
        return;
    }
    let Some((name, value)) = read_variable(|bytes| {
        // SAFETY: the current server message's stream is open for this client.
        unsafe { PlayerClient::read_message(client, bytes) }
    }) else {
        return;
    };
    // SAFETY: the native player owns the live variable table.
    let table = unsafe { &raw mut (*player).variables };
    // SAFETY: the constructed table and validated name live through the native setter.
    unsafe { NamedFloatTable::set(table, &name, value) };
    ctx.resume = sites::C_PLAYER_CLIENT_DISPATCH_MESSAGES__1F;
}

pub(super) fn build(setup: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (capability, _) = hook::redirect_call(
        sites::C_PLAYER_CLIENT_ON_STRING_EVENT__32,
        [0xE8, 0xD9, 0x01, 0xF9, 0xFF],
        accept_capability as *const () as usize,
    )?;
    let mut writes = vec![
        Labelled {
            label: "GuestSyncVars reset guest capabilities at login".to_owned(),
            write: hook::context_hook(
                sites::C_PLAYER_CLIENT_ON_LOGIN_ACCEPTED,
                &[0x51, 0x56, 0x8B, 0xF1, 0x8D, 0x54, 0x24, 0x04],
                Mode::After,
                reset_capabilities,
                0,
            )?,
        },
        Labelled {
            label: "GuestSyncVars read advertised guest variables".to_owned(),
            write: capability,
        },
    ];
    let options = &setup.options.eix;
    if options.plugin_scripts && options.plugin_test && options.legacy_scripts {
        writes.push(Labelled {
            label: "GuestSyncVars read legacy server variables".to_owned(),
            write: hook::context_hook(
                sites::C_PLAYER_CLIENT_DISPATCH_MESSAGES__3C,
                &[0x8B, 0x4C, 0x24, 0x0C, 0x8B, 0x56, 0x28],
                Mode::Before,
                receive_legacy_server_variable,
                0,
            )?,
        });
    }
    if !setup.options.eix.guest_sync_vars.is_empty() {
        writes.push(Labelled {
            label: "GuestSyncVars receive the sender's variable".to_owned(),
            write: hook::context_hook(
                sites::C_PLAYER_SERVER_RECEIVE_MESSAGES__100,
                &[0x8B, 0x4C, 0x24, 0x0C, 0x8B, 0x56, 0x2C],
                Mode::Before,
                receive_variable,
                0,
            )?,
        });
        if ALLOWED
            .set(setup.options.eix.guest_sync_vars.clone())
            .is_err()
        {
            crate::log::info(
                "fixes",
                "guest variable list already installed",
                "GuestSyncVars",
            );
        }
    }
    Ok(writes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(mut bytes: &[u8]) -> Option<(CString, f32)> {
        read_variable(|out| {
            let Some((part, rest)) = bytes.split_at_checked(out.len()) else {
                return false;
            };
            out.copy_from_slice(part);
            bytes = rest;
            true
        })
    }

    #[test]
    fn sync_accepts_only_complete_finite_named_writes() {
        assert_eq!(
            decode(&[1, 0, 0, 128, 63, 1, 0, b'x']),
            Some((c"x".to_owned(), 1.0))
        );
        assert!(decode(&[1, 0, 0, 128, 63, 2, 0, b'x']).is_none());
        assert!(decode(&[1, 0, 0, 128, 63, 1, 0, 0]).is_none());
        assert!(decode(&[1, 0, 0, 128, 127, 1, 0, b'x']).is_none());
        assert!(decode(&[2, 0, 0, 128, 63, 1, 0, b'x']).is_none());
    }
}
