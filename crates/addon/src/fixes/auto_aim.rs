//! AutoAim chooses the head for a clicked attack without a body part and for an enemy that a unit under the party
//! AI (party characters, units a script adds or gives UMPlayer, charmed units) picks itself.

use eix_core::ei_plugin::AsiFile;
use eix_engine::group::SiteWrite;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// Let the external plugin control the same attack orders when it is present.
pub(super) fn off(setup: &Setup) -> Option<String> {
    if !setup.options.eix.auto_aim {
        return Some("[EIPlugin] AutoAim is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    // Click attacks: the switch's default is `mov dword [esp+8], 6`. The explicit parts have their own cases.
    // Player mode: `push 6` where a character attacks an enemy it picked; the resumed ordered attack at +0xFB stays
    // random, as in EI_Plugin. Part 0 is the head in both paths.
    Ok(vec![
        Labelled {
            label: "AutoAim click attack".to_owned(),
            write: SiteWrite::plain(
                eix_sites::C_BATTLE_SCREEN_ATTACK_UNIT__75,
                &[0xC7, 0x44, 0x24, 0x08, 0x06, 0x00, 0x00, 0x00],
                &[0xC7, 0x44, 0x24, 0x08, 0x00, 0x00, 0x00, 0x00],
            )?,
        },
        Labelled {
            label: "AutoAim attack on a chosen enemy".to_owned(),
            write: SiteWrite::plain(
                eix_sites::PLAYER_MODE_UPDATE_COMBAT__44C,
                &[0x6A, 0x06],
                &[0x6A, 0x00],
            )?,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_aim_yields_to_external_plugin_builds() {
        let mut setup = Setup::default();
        assert!(off(&setup).is_some());
        setup.options.eix.auto_aim = true;
        assert!(off(&setup).is_none());
        for plugin in [AsiFile::Supported, AsiFile::Unsupported] {
            setup.ei_plugin = plugin;
            assert!(off(&setup).is_some());
        }
    }
}
