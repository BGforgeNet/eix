//! EI_Plugin fixes for item damage text and unit skin refresh.
#![expect(unsafe_code, reason = "reads the client's live figure pointer")]

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::unit::MapObject;
use eix_engine::hook::{self, Context, Mode};

use crate::groups::{BuildError, Labelled, bytes};
use crate::setup::Setup;

pub(super) fn off(setup: &Setup) -> Option<String> {
    if !setup.options.eix.plugin_fixes {
        return Some("[EIPlugin] Fixes is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "C" fn refresh_skins(_: usize, ctx: &mut Context) {
    let unit = ctx.eax as *const MapObject;
    // SAFETY: EAX points to the live unit whose type RefreshSkins just tested.
    if unsafe { (*unit).figure.is_null() } {
        ctx.resume = eix_sites::C_UNIT_CLIENT_SPECIFIC_REFRESH_SKINS__F2;
    }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    Ok(vec![
        bytes(
            "PluginFixes decimal item damage",
            eix_sites::ITEM_DAMAGE_LISTS__61,
            &[0x74, 0x1E],
            &[0xEB, 0x1E],
        )?,
        Labelled {
            label: "PluginFixes refresh unit skins".to_owned(),
            write: hook::context_hook(
                eix_sites::C_UNIT_CLIENT_SPECIFIC_REFRESH_SKINS__32,
                &[0x0F, 0x85, 0xBA, 0, 0, 0],
                Mode::Drop,
                refresh_skins,
                0,
            )?,
        },
    ])
}
