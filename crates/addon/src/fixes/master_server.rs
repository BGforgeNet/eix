//! A master server chosen in eix.ini supplies the game's own multiplayer list and registration path.
#![expect(unsafe_code, reason = "assigns the game's master server CString")]

use std::ffi::CString;
use std::sync::OnceLock;

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::mfc::{self, GameString};
use eix_engine::group::SiteWrite;
use eix_engine::hook;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

static MASTER_SERVER: OnceLock<CString> = OnceLock::new();

pub(super) fn off(setup: &Setup) -> Option<String> {
    if setup.options.eix.master_server.is_empty() {
        return Some("[EIPlugin] MasterServer is empty".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "thiscall" fn set_master(
    destination: *mut GameString,
    _: *const GameString,
) -> *mut GameString {
    if let Some(master) = MASTER_SERVER.get() {
        // SAFETY: both patched calls assign to the live master-server CString on the game's thread.
        unsafe { mfc::assign(destination, master) };
    }
    destination
}

pub(super) fn build(setup: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let master = CString::new(setup.options.eix.master_server.as_bytes())
        .map_err(|error| error.to_string())?;
    let (read_file, _) = hook::redirect_call(
        eix_sites::TEXT_45A320,
        [0xE8, 0x84, 0x67, 0x2A, 0],
        set_master as *const () as usize,
    )?;
    let (read_registry, _) = hook::redirect_call(
        eix_sites::GAME_OPTIONS_LOAD_FROM_REGISTRY__12E8,
        [0xE8, 0xAC, 0x45, 0x2A, 0],
        set_master as *const () as usize,
    )?;
    let _ = MASTER_SERVER.set(master);
    Ok(vec![
        Labelled {
            label: "MasterServer read game configuration".to_owned(),
            write: read_file,
        },
        Labelled {
            label: "MasterServer read game registry".to_owned(),
            write: read_registry,
        },
        Labelled {
            label: "MasterServer preserve saved game configuration".to_owned(),
            write: SiteWrite::nop(
                eix_sites::TEXT_45B190,
                &[
                    0x51, 0x8D, 0x86, 0x68, 0x02, 0, 0, 0x8B, 0xCC, 0x89, 0x64, 0x24, 0x18, 0x50,
                    0xE8, 0x42, 0x55, 0x2A, 0, 0x68, 0x50, 0x4B, 0x78, 0, 0x8D, 0x4E, 0x1C, 0x88,
                    0x9C, 0x24, 0x2C, 0x04, 0, 0, 0xE8, 0x09, 0xE2, 0xFB, 0xFF, 0x50, 0x8D, 0x4C,
                    0x24, 0x1C, 0xE8, 0x9F, 0xBC, 0x23, 0,
                ],
            ),
        },
        Labelled {
            label: "MasterServer preserve saved game registry".to_owned(),
            write: SiteWrite::nop(
                eix_sites::GAME_OPTIONS_SAVE_TO_REGISTRY__DD0,
                &[
                    0x51, 0x8D, 0x86, 0x68, 0x02, 0, 0, 0x8B, 0xCC, 0x89, 0x64, 0x24, 0x14, 0x50,
                    0xE8, 0xA2, 0x33, 0x2A, 0, 0x68, 0x50, 0x4B, 0x78, 0, 0x8D, 0x4E, 0x1C, 0xE8,
                    0x70, 0xC0, 0xFB, 0xFF, 0x50, 0x8D, 0x4C, 0x24, 0x18, 0xE8, 0x66, 0xAC, 0x23,
                    0,
                ],
            ),
        },
    ])
}
