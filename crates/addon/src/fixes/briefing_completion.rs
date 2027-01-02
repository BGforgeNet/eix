//! In a network game, host or guest, a finished conversation marks its topic done and queues its completion
//! script locally, after the game has sent the completion to the server.
#![expect(
    unsafe_code,
    reason = "reads the game's briefing arguments and queues a game script"
)]

use std::ffi::CStr;

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::script::{MISSION_SCRIPT, Script};
use eix_engine::game::world::SERVER_WORLD_ZONE_MODE;
use eix_engine::hook::{self, Context, Mode};

use crate::groups::{BuildError, Labelled};
use crate::setup::{Setup, c_string_until_nul};

const BASE_ZONE_MODE: u32 = 3;

pub(super) fn off(setup: &Setup) -> Option<String> {
    if !setup.options.eix.briefings {
        return Some("[EIPlugin] Briefings is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "C" fn queue(_: usize, ctx: &mut Context) {
    // The network path already sent the completion request and cleaned up its temporary array.
    ctx.resume = eix_sites::C_WORLD_SERVER_COMPLETE_BRIEFING__4D7;
    let (Some(player), Some(topic)) = (ctx.stack_word(0xA8 / 4), ctx.stack_word(0xAC / 4)) else {
        return;
    };
    if topic == 0 {
        return;
    }
    // SAFETY: CompleteBriefing takes a pointer to a NUL-terminated topic as its second argument.
    let topic = unsafe { CStr::from_ptr(topic as *const _) }.to_bytes();
    let player = player.cast_signed().to_string();
    let command = c_string_until_nul(
        &[
            b"WorldScript( GSSetVar( ",
            player.as_bytes(),
            b",\"",
            topic,
            b"\",2 ) #OnBriefingComplete( ",
            player.as_bytes(),
            b",\"",
            topic,
            b"\" ) )",
        ]
        .concat(),
    );
    let script = MISSION_SCRIPT.as_ptr();
    // SAFETY: CompleteBriefing runs on the game's thread, with its world script constructed.
    unsafe { Script::append_text(script, &command) };
    // SAFETY: the live server world owns this mode word, including for a guest's local base.
    if unsafe { SERVER_WORLD_ZONE_MODE.read() } == BASE_ZONE_MODE {
        for _ in 0..5 {
            // SAFETY: the briefing's script is live on the game's thread, as on the host's completion path.
            unsafe { Script::tick(script) };
        }
    }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let write = hook::context_hook(
        eix_sites::C_WORLD_SERVER_COMPLETE_BRIEFING__83,
        &[0xE9, 0x4F, 0x04, 0x00, 0x00],
        Mode::Drop,
        queue,
        0,
    )?;
    Ok(vec![Labelled {
        label: "BriefingCompletion".to_owned(),
        write,
    }])
}
