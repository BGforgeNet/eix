//! SectorMapCheck (eix.ini `[Debug] SectorMapCheck`): after `CWorldServer::RemoveObject` 0x5935C0 and after
//! `CWorldServer::ResetZone` 0x58B250, looks for unit entries of the sector map that outlived their unit, logs them
//! and unlinks them. A removed unit has no entry left once its removal returns; once the zone reset returns, the zone
//! has no object, so every unit entry left is one. The walk compares entries with the removed unit's address and
//! never reads a unit; the unlink is the list's own `RemoveAt` 0x4050C0.
//!
//! A world being cleared (`ResetState` 0x58B600) resets the AI map right after its zone reset, so entries found
//! there would have done no harm; with the engine fixes on (SectorMapZoneReset), none are left there.
#![expect(
    unsafe_code,
    reason = "wraps the game's removal and zone reset and unlinks nodes of the game's sector lists"
)]

use core::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use eix_engine::game::mfc::PtrList;
use eix_engine::game::object::{CLASS_UNIT, EngineObject};
use eix_engine::game::world::{SECTOR_MAP, SectorMap, World};
use eix_engine::hook;
use eix_sites::Site;

use super::Warnings;
use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// `push -1; push <exception handler>`: each function's start.
const REMOVE_OBJECT: Site = eix_sites::C_WORLD_SERVER_REMOVE_OBJECT;
const REMOVE_OBJECT_PROLOGUE: [u8; 7] = [0x6A, 0xFF, 0x68, 0x50, 0x61, 0x72, 0x00];
const RESET_ZONE: Site = eix_sites::C_WORLD_SERVER_RESET_ZONE;
const RESET_ZONE_PROLOGUE: [u8; 7] = [0x6A, 0xFF, 0x68, 0x00, 0x5A, 0x72, 0x00];

/// `void __thiscall CWorldServer::RemoveObject(int id)`, `ret 4`.
type RemoveObject = unsafe extern "thiscall" fn(*mut World, i32);
/// `void __thiscall CWorldServer::ResetZone()`, plain `ret`.
type ResetZone = unsafe extern "thiscall" fn(*mut World);

static ORIGINAL_REMOVE_OBJECT: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL_RESET_ZONE: AtomicUsize = AtomicUsize::new(0);

static WARNINGS: Warnings = Warnings::new("SectorMapCheck");

/// Unlinks every unit entry `stale` picks; how many it unlinked.
fn unlink(stale: impl Fn(*mut c_void) -> bool) -> usize {
    // SAFETY: the server's map, on the game's thread; nothing changes it during the walk but the unlinks below.
    let entries = unsafe { SectorMap::unit_entries(SECTOR_MAP.as_ptr()) };
    let mut unlinked = 0;
    for entry in entries {
        // SAFETY: a node the walk listed; the unlinks before it touched other nodes, which keep their elements.
        if stale(unsafe { (*entry.node).data }) {
            // SAFETY: a node of that list, unlinked once.
            unsafe { PtrList::remove_at(entry.list, entry.node) };
            unlinked += 1;
        }
    }
    unlinked
}

extern "thiscall" fn remove_object(world: *mut World, id: i32) {
    // SAFETY: the game's server world, on its thread.
    let object = unsafe { World::find_object(world, id) };
    // SAFETY: the object the world lists under `id`, live until the removal.
    let unit = (!object.is_null() && unsafe { EngineObject::class_id(object) } == CLASS_UNIT)
        .then_some(object.cast::<c_void>());
    // SAFETY: the trampoline runs the original, which has this type.
    let original =
        unsafe { hook::as_fn_at::<RemoveObject>(ORIGINAL_REMOVE_OBJECT.load(Ordering::Relaxed)) };
    // SAFETY: the game's arguments, passed on.
    unsafe { original(world, id) };
    if let Some(unit) = unit {
        let n = unlink(|element| element == unit);
        if n > 0 {
            WARNINGS
                .warn(|| format!("unit {id} removed with {n} sector-map entries left: unlinked"));
        }
    }
}

extern "thiscall" fn reset_zone(world: *mut World) {
    // SAFETY: the trampoline runs the original, which has this type.
    let original =
        unsafe { hook::as_fn_at::<ResetZone>(ORIGINAL_RESET_ZONE.load(Ordering::Relaxed)) };
    // SAFETY: the game's argument, passed on.
    unsafe { original(world) };
    let n = unlink(|_| true);
    if n > 0 {
        WARNINGS.warn(|| format!("zone reset with {n} sector-map unit entries left: unlinked"));
    }
}

/// Off unless eix.ini sets `[Debug] SectorMapCheck`.
pub(super) fn off(setup: &Setup) -> Option<String> {
    (setup.options.eix.debug.sector_map_check == 0).then(|| "SectorMapCheck is 0".to_owned())
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (remove, remove_trampoline) = hook::replace_function(
        REMOVE_OBJECT,
        &REMOVE_OBJECT_PROLOGUE,
        remove_object as *const () as usize,
    )?;
    let (reset, reset_trampoline) = hook::replace_function(
        RESET_ZONE,
        &RESET_ZONE_PROLOGUE,
        reset_zone as *const () as usize,
    )?;
    ORIGINAL_REMOVE_OBJECT.store(remove_trampoline, Ordering::Relaxed);
    ORIGINAL_RESET_ZONE.store(reset_trampoline, Ordering::Relaxed);
    Ok(vec![
        Labelled {
            label: "SectorMapCheck #0".to_owned(),
            write: remove,
        },
        Labelled {
            label: "SectorMapCheck #1".to_owned(),
            write: reset,
        },
    ])
}
