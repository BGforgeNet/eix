//! SectorMapZoneReset: `CWorldServer::ResetZone` 0x58B250 takes each object off the sector map before it frees it,
//! as `RemoveObject` 0x59364D does. The game freed them without a `Remove`, which is safe only where the AI map was
//! reset first: `LoadMap` 0x595C70 resets it (0x595CB0) when the map changes, but a zone on the same map (another
//! .mob file for it) skips that and calls `ResetZone` (0x595E87) with every old unit still in the sector lists, for
//! the AI's next sector query to read freed memory.
//!
//! The hook is the loop over the object map (0x58B458, ECX the object), before the object's `ClearState` (slot 5);
//! the release that frees the objects follows the loop (0x58B4A5). Where the map changed, the new map's lists hold
//! none of the old objects, and `Remove` finds nothing there and changes nothing; where the world is cleared
//! (`ResetState` 0x58B606), the objects leave the map before it is torn down.
#![expect(
    unsafe_code,
    reason = "calls the game's sector-map Remove for the object the game is about to free"
)]

use eix_engine::game::object::{CLASS_MAGIC_TRAP, EngineObject};
use eix_engine::game::unit::MapObject;
use eix_engine::game::world::{SECTOR_MAP, SectorMap};
use eix_engine::hook::{self, Context, Mode};
use eix_sites::Site;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// `mov eax, [ecx]; call [eax + 0x14]`: the object's `ClearState`.
const SITE: Site = eix_sites::C_WORLD_SERVER_RESET_ZONE__208;
const ORIGINAL: [u8; 5] = [0x8B, 0x01, 0xFF, 0x50, 0x14];

extern "C" fn handler(_: usize, ctx: &mut Context) {
    let object = core::ptr::with_exposed_provenance_mut::<MapObject>(ctx.ecx as usize);
    // SAFETY: ECX is a live object of the object map, which the game releases only after the loop, on its thread.
    if unsafe { EngineObject::class_id(object.cast()) } != CLASS_MAGIC_TRAP {
        // SAFETY: the server's map and the live object, on the game's thread.
        unsafe { SectorMap::remove(SECTOR_MAP.as_ptr(), object) };
    }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    // After: the handler runs first, then `ClearState`; the handler keeps the resume address, and `ClearState` does not
    // reach `ResetZone` again.
    Ok(vec![Labelled {
        label: "SectorMapZoneReset #0".to_owned(),
        write: hook::context_hook(SITE, &ORIGINAL, Mode::After, handler, 0)?,
    }])
}
