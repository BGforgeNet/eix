//! Multiplayer pause policies for player messages and native server pause requests.
#![expect(
    unsafe_code,
    reason = "reads the server session and calls its announcement method"
)]

use std::cell::Cell;
use std::ffi::c_void;

use eix_core::ei_plugin::AsiFile;
use eix_core::eix_ini::MultiplayerPause;
use eix_engine::game::mfc::{self, GameString};
use eix_engine::game::net::{is_multiplayer_client, live_server};
use eix_engine::game::text::{self, TEXTS};
use eix_engine::game::world::World;
use eix_engine::group::SiteWrite;
use eix_engine::hook::{self, Context, Mode};

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

thread_local! {
    static RESUME_NOTICE: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn off(setup: &Setup) -> Option<String> {
    if setup.options.eix.multiplayer_pause == MultiplayerPause::Original {
        return Some("[EIPlugin] Pause uses the game's rules".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

/// The pause byte the native message handler read into `[esp+7]`.
fn requests_pause(ctx: &Context) -> bool {
    ctx.stack_word(1).is_some_and(|word| word >> 24 != 0)
}

extern "C" fn announce_both(_: usize, ctx: &mut Context) {
    ctx.resume = eix_sites::C_PLAYER_SERVER_ON_PAUSE__42;
}

extern "C" fn announce(_: usize, ctx: &mut Context) {
    // SAFETY: this is OnPause's announcement path for a live hosted session.
    let Some(server) = (unsafe { live_server() }) else {
        return;
    };
    let previous = RESUME_NOTICE.replace(!requests_pause(ctx));
    // SAFETY: AnnounceText takes a text index, player name and message flag in that order.
    let announce_text = unsafe {
        hook::as_fn::<unsafe extern "thiscall" fn(*mut c_void, u32, *const u8, u32)>(
            eix_sites::SERVER_SESSION_ANNOUNCE_TEXT,
        )
    };
    // SAFETY: EAX holds the player's name from the game's session record; the native call uses it the same way.
    unsafe { announce_text(server, 12, ctx.eax as *const u8, 0) };
    RESUME_NOTICE.set(previous);
}

extern "C" fn resume_text(_: usize, ctx: &mut Context) {
    // The displaced push has already put the native pause key on the stack.
    if RESUME_NOTICE.get() {
        ctx.set_stack_word(0, c"reserved_03".as_ptr() as u32);
    }
}

extern "C" fn resume_fallback(_: usize, ctx: &mut Context) {
    if !RESUME_NOTICE.get() {
        return;
    }
    let template = ctx.stack() as *mut GameString;
    // SAFETY: MessageText just filled the constructed CString at ESP with the resume text.
    let current = unsafe { &*template };
    // SAFETY: MessageText owns this CString and cannot change it while the callback reads it.
    let text = unsafe { current.as_bytes() };
    let format = match text {
        b"reserved" | b"reserved_03" | b"" => {
            // Stock English and German both use "reserved". Their pause formats identify the archive.
            // SAFETY: the native lookup immediately above used this live text manager on the same thread.
            let texts = unsafe { TEXTS.read() };
            // SAFETY: the earlier borrow of the constructed string has ended. The lookup replaces its contents.
            unsafe { text::get_string(texts, c"reserved_02", template) };
            // SAFETY: GetString left the same constructed CString holding the pause format.
            let pause = unsafe { &*template };
            // SAFETY: the CString remains unchanged for this read.
            if unsafe { pause.as_bytes() }.starts_with(b"Spieler %s") {
                c"Spiel von %s fortgesetzt"
            } else {
                c"Game resumed by player %s"
            }
        }
        b"reserviert" | b"Reserviert" => c"Spiel von %s fortgesetzt",
        // Stock Russian placeholder and the resume format, in Windows-1251.
        b"\xC7\xE0\xF0\xE5\xE7\xE5\xF0\xE2\xE8\xF0\xEE\xE2\xE0\xED\xEE" => {
            c"\xC8\xE3\xF0\xEE\xEA %s \xE2\xFB\xEA\xEB\xFE\xF7\xE8\xEB \xF0\xE5\xE6\xE8\xEC \xEF\xE0\xF3\xE7\xFB"
        }
        _ => return,
    };
    // SAFETY: the constructed CString lives through MessageText's following native formatting call.
    unsafe { mfc::assign(template, format) };
}

extern "C" fn disable_pausing(_: usize, ctx: &mut Context) {
    // SAFETY: OnPause runs on the game's network/game thread with its session globals constructed.
    if unsafe { live_server() }.is_some() {
        ctx.resume = if requests_pause(ctx) {
            eix_sites::C_PLAYER_SERVER_ON_PAUSE__9A
        } else {
            eix_sites::C_PLAYER_SERVER_ON_PAUSE__81
        };
    } else {
        // SAFETY: as above. The native instructions this replaces call the same function and only read AL.
        ctx.eax = u32::from(unsafe { is_multiplayer_client() });
    }
}

extern "thiscall" fn set_server_paused(world: *mut World, value: u8) {
    // SAFETY: the game's server-world setter runs on the game thread with the session globals constructed.
    if value == 0 || unsafe { live_server() }.is_none() {
        // SAFETY: the native thiscall passes its live world in ECX.
        unsafe { (*world).paused = value };
    }
}

pub(super) fn build(setup: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let mode = setup.options.eix.multiplayer_pause;
    match mode {
        MultiplayerPause::Original => Ok(vec![]),
        MultiplayerPause::Disabled => Ok(vec![
            Labelled {
                label: "MultiplayerPause disable pauses".to_owned(),
                write: hook::context_hook(
                    eix_sites::C_PLAYER_SERVER_ON_PAUSE__19,
                    &[0xB9, 0x20, 0xFE, 0x7A, 0x00, 0xE8, 0x5D, 0xF9, 0xF0, 0xFF],
                    Mode::Drop,
                    disable_pausing,
                    0,
                )?,
            },
            Labelled {
                label: "MultiplayerPause block native server pauses".to_owned(),
                write: SiteWrite::jmp(
                    eix_sites::C_WORLD_SET_SERVER_PAUSED,
                    &[0x8A, 0x44, 0x24, 0x04, 0x88, 0x41, 0x6C, 0xC2, 0x04, 0x00],
                    set_server_paused as *const () as usize,
                )?,
            },
        ]),
        MultiplayerPause::Host | MultiplayerPause::Everyone => {
            let mut writes = vec![
                Labelled {
                    label: "MultiplayerPause check both requests".to_owned(),
                    write: hook::context_hook(
                        eix_sites::C_PLAYER_SERVER_ON_PAUSE__3A,
                        &[0x8A, 0x44, 0x24, 0x07, 0x84, 0xC0, 0x74, 0x3F],
                        Mode::Drop,
                        announce_both,
                        0,
                    )?,
                },
                Labelled {
                    label: "MultiplayerPause announce both requests".to_owned(),
                    write: hook::context_hook(
                        eix_sites::C_PLAYER_SERVER_ON_PAUSE__71,
                        &[
                            0x8B, 0x0D, 0xDC, 0xB5, 0x79, 0x00, 0x6A, 0x00, 0x50, 0x6A, 0x0C, 0xE8,
                            0x4F, 0xA9, 0xDA, 0xFF,
                        ],
                        Mode::Drop,
                        announce,
                        0,
                    )?,
                },
                Labelled {
                    label: "MultiplayerPause localize resume notice".to_owned(),
                    write: hook::context_hook(
                        eix_sites::C_INTERFACE_3D_MESSAGE_TEXT__9E,
                        &[0x68, 0xEC, 0x30, 0x79, 0x00],
                        Mode::Before,
                        resume_text,
                        0,
                    )?,
                },
                Labelled {
                    label: "MultiplayerPause replace reserved resume text".to_owned(),
                    write: hook::context_hook(
                        eix_sites::C_INTERFACE_3D_MESSAGE_TEXT__C1,
                        &[0x8B, 0x44, 0x24, 0x24, 0x85, 0xC0],
                        Mode::Before,
                        resume_fallback,
                        0,
                    )?,
                },
            ];
            if mode == MultiplayerPause::Everyone {
                writes.push(Labelled {
                    label: "MultiplayerPause use requesting player".to_owned(),
                    write: SiteWrite::plain(
                        eix_sites::C_PLAYER_SERVER_ON_PAUSE__50,
                        &[0x39, 0x42, 0x1C, 0x75, 0x45], // cmp [edx+1c], eax; jne to the exit
                        &[0x8B, 0x42, 0x1C, 0x90, 0x90], // mov eax, [edx+1c]
                    )?,
                });
            }
            Ok(writes)
        }
    }
}
