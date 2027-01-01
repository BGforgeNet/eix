//! NPlayers sets the host's player slider and makes room in the HUD for larger sessions.
#![expect(
    unsafe_code,
    reason = "queries the game session from the portrait layout"
)]

use eix_core::ei_plugin::AsiFile;
use eix_core::eix_ini::DEFAULT_MULTIPLAYER_LIMIT;
use eix_engine::game::net::is_multiplayer_client;
use eix_engine::hook::{self, Context, Mode};

use crate::groups::{BuildError, Labelled, bytes};
use crate::setup::Setup;

pub(super) fn off(setup: &Setup) -> Option<String> {
    if setup.options.eix.multiplayer_limit == DEFAULT_MULTIPLAYER_LIMIT {
        return Some("[EIPlugin] NPlayers uses the game's limit".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "C" fn portrait_columns(columns: usize, ctx: &mut Context) {
    // SAFETY: AddPortrait runs on the game's UI thread, after the session globals are constructed.
    if unsafe { is_multiplayer_client() } {
        ctx.edi = columns as u32;
    }
}

extern "C" fn compact_width(_: usize, ctx: &mut Context) {
    // This block is reached from AddPortrait's multiplayer branch only.
    ctx.ecx = 20;
}

extern "C" fn portrait_depth(_: usize, ctx: &mut Context) {
    // SAFETY: as for portrait_columns. This hook sits after the native depth has been pushed.
    if unsafe { is_multiplayer_client() } {
        ctx.set_stack_word(0, 9.1875_f32.to_bits());
    }
}

pub(super) fn build(setup: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let limit = setup.options.eix.multiplayer_limit;
    let slider_end = limit - 1;
    let mut writes = vec![
        bytes(
            "MultiplayerSlots slider range",
            eix_sites::C_MP_CONNECT_SCREEN_CREATE__837,
            &[0x6A, 5],
            &[0x6A, slider_end],
        )?,
        bytes(
            "MultiplayerSlots initial slider position",
            eix_sites::C_MP_CONNECT_SCREEN_CREATE__8C1,
            &[0x6A, 5],
            &[0x6A, slider_end],
        )?,
        bytes(
            "MultiplayerSlots initial room limit",
            eix_sites::C_MP_CONNECT_SCREEN_CREATE__8CD,
            &[0xC7, 0x86, 0x98, 0x01, 0, 0, 6, 0, 0, 0],
            &[0xC7, 0x86, 0x98, 0x01, 0, 0, limit, 0, 0, 0],
        )?,
        Labelled {
            label: "MultiplayerSlots portrait columns".to_owned(),
            write: hook::context_hook(
                eix_sites::C_HUD_PORTRAITS_ADD_PORTRAIT__9,
                &[0xBF, 6, 0, 0, 0],
                Mode::Before,
                portrait_columns,
                usize::from(limit.max(7)),
            )?,
        },
    ];
    if limit > 6 {
        writes.extend([
            bytes(
                "MultiplayerSlots chat panel origin",
                eix_sites::C_CHAT_WINDOW_CONSTRUCT__77,
                &[0xC7, 0x86, 0xD8, 0, 0, 0, 0xD0, 1, 0, 0],
                &[0xC7, 0x86, 0xD8, 0, 0, 0, 0, 0, 0, 0],
            )?,
            bytes(
                "MultiplayerSlots chat panel position",
                eix_sites::C_CHAT_WINDOW_CONSTRUCT__C3,
                &[0x68, 0xD0, 1, 0, 0],
                &[0x68, 0, 0, 0, 0],
            )?,
            bytes(
                "MultiplayerSlots chat status column",
                eix_sites::C_CHAT_WINDOW_UPDATE__5A,
                &[0xBE, 0x18, 1, 0, 0],
                &[0xBE, 0xE8, 2, 0, 0],
            )?,
        ]);
    }
    if limit > 7 {
        writes.extend([
            Labelled {
                label: "MultiplayerSlots compact portrait width".to_owned(),
                write: hook::context_hook(
                    eix_sites::C_HUD_PORTRAITS_ADD_PORTRAIT__126,
                    &[0x8D, 0x44, 0x24, 0x44, 0x89, 0x4C, 0x24, 0x4C],
                    Mode::After,
                    compact_width,
                    0,
                )?,
            },
            bytes(
                "MultiplayerSlots centre compact portraits",
                eix_sites::C_HUD_PORTRAITS_ADD_PORTRAIT__160,
                &[0x8D, 0x44, 0xD1, 0xD8], // lea eax, [ecx+edx*8-40]
                &[0x8D, 0x44, 0x91, 0xEC], // lea eax, [ecx+edx*4-20]
            )?,
            bytes(
                "MultiplayerSlots space compact portraits",
                eix_sites::C_HUD_PORTRAITS_ADD_PORTRAIT__177,
                &[
                    0xC7, 0x44, 0x24, 0x48, 40, 0, 0, 0, 0x8D, 0x04, 0xD1, 0x8D, 0x7C, 0x07, 0xD8,
                ],
                &[
                    0xC7, 0x44, 0x24, 0x48, 20, 0, 0, 0, 0x8D, 0x04, 0x91, 0x8D, 0x7C, 0x07, 0xEC,
                ],
            )?,
            Labelled {
                label: "MultiplayerSlots compact portrait depth".to_owned(),
                write: hook::context_hook(
                    eix_sites::C_HUD_PORTRAITS_ADD_PORTRAIT__1DF,
                    &[0x68, 0, 0, 0xE0, 0x40],
                    Mode::Before,
                    portrait_depth,
                    0,
                )?,
            },
        ]);
    }
    Ok(writes)
}
