//! SectorMapDuplicate: `CSectorMap::Add` 0x5C0DF0 takes the object's old entry off the map first, where the game
//! appended a second one. Add never looks for an entry, and two approach steps call it on a target they took off
//! the map around a path search (`Remove` 0x54D654, path 0x54D6A8, `Add` 0x54D6BE; 0x54E828, 0x54E877,
//! 0x54E8A3), while the path search takes the walker off and puts it back itself (0x5BB3D5, then 0x5BB3F4 and the
//! other exits). A unit whose order targets itself, such as a walking unit casting on itself, ends up there twice;
//! deleting it removes one entry, and the other points at freed memory for the AI's next sector query.
#![expect(
    unsafe_code,
    reason = "calls the game's sector-map Remove and the original Add for the object the game passes"
)]

use std::sync::atomic::{AtomicUsize, Ordering};

use eix_engine::game::unit::MapObject;
use eix_engine::game::world::SectorMap;
use eix_engine::hook;
use eix_sites::Site;

use super::Warnings;
use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// `push ebp; mov ebp, esp; sub esp, 0xC`.
const SITE: Site = eix_sites::C_SECTOR_MAP_ADD;
const ORIGINAL: [u8; 6] = [0x55, 0x8B, 0xEC, 0x83, 0xEC, 0x0C];

/// `bool __thiscall CSectorMap::Add(CMapObject*)`, `ret 4`; the result is in AL alone.
type Add = unsafe extern "thiscall" fn(*mut SectorMap, *mut MapObject) -> u8;

/// The trampoline that runs the original.
static ORIGINAL_ADD: AtomicUsize = AtomicUsize::new(0);

static WARNINGS: Warnings = Warnings::new("SectorMapDuplicate");

extern "thiscall" fn sector_map_add(this: *mut SectorMap, object: *mut MapObject) -> u8 {
    // SAFETY: the game passes its map and a live object, on its thread.
    if unsafe { SectorMap::remove(this, object) } {
        // SAFETY: as above.
        let id = unsafe { (*object).transform.base.id };
        WARNINGS
            .warn(|| format!("object {id} added to the sector map twice: its old entry removed"));
    }
    // SAFETY: the trampoline runs the original, which has this type.
    let original: Add = unsafe { hook::as_fn_at(ORIGINAL_ADD.load(Ordering::SeqCst)) };
    // SAFETY: the game's arguments, passed on.
    unsafe { original(this, object) }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (write, trampoline) =
        hook::replace_function(SITE, &ORIGINAL, sector_map_add as *const () as usize)?;
    ORIGINAL_ADD.store(trampoline, Ordering::SeqCst);
    Ok(vec![Labelled {
        label: "SectorMapDuplicate #0".to_owned(),
        write,
    }])
}
