//! SectorMapDuplicate: `CSectorMap::Add` 0x5C0DF0 takes the object's old entry off the map first, where the game
//! appended a second one. Add never looks for an entry, and callers that take an object off the map, call code that
//! takes it off and puts it back itself, then put it back again, list it twice:
//!
//! - two approach steps, around a path search (`Remove` 0x54D654, path 0x54D6A8, `Add` 0x54D6BE; 0x54E828,
//!   0x54E877, 0x54E8A3) that takes the walker off and puts it back (0x5BB3D5, then 0x5BB3F4 and the other exits):
//!   a unit whose order targets itself, such as a walking unit casting on itself;
//! - `Lever::SetState` 0x52B7A0, which lifts the units around it (0x52B91D), resyncs a unit it moves
//!   (`ResyncWithUnit` 0x554450, whose `SetStanding(0)` 0x5467B0 removes and adds a unit that stood idle) and puts
//!   them back (0x52BA6E): a lever, door or gate changing state over an idle unit;
//! - the script command `SetCP` on an object that is no unit, which lifts the units around the object's new place
//!   (0x4B8E0C), resyncs those it moves (`ResyncWithUnit` 0x4B8EB4) and puts them back (0x4B8EBF): a prop moved
//!   onto idle units;
//! - `CUnitServer::Resettle` 0x553260 (0x55328D, 0x55331B), when a scale change finds no free cell and its lethal
//!   hit (0x55330F) runs `SetDead(1)` 0x546720, which removes and adds the unit.
//!
//! Deleting the object removes one entry, and the other points at freed memory for the AI's next sector query.
//! Taking the old entry off inside Add covers the setters' own Add as well as the callers'.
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
    // SAFETY: the game passes its map and a live object, on its thread. Remove can unlink an entry and still return
    // false (its footprint step failed); that entry is gone too, only unlogged.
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
