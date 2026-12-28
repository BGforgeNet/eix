//! SectorMapReusedId: when `CWorldServer::CreateObject` 0x5927C0 files a new object under an id another object holds,
//! the old object leaves the sector map and the update map first, as `RemoveObject` 0x5935C0 takes an object out of
//! them. The game overwrote the id's entry and left the old object listed: its sector entry outlived it, and the AI
//! read freed memory at its next sector query. A .mob file loaded again (`AddMob` with SpellAddon's
//! `infiniteaddmobspawn` and without `MultipleLoadingMobs`), two .mob files that share ids, or ids masked to 16 bits
//! (`expirementalfxes` 2 to 4) reach it.
//!
//! Each of the three filing paths (units and objects 0x592AB9, magic traps 0x592C26, levers and quick effects
//! 0x5930A8) gets the id's entry from the object map's find-or-insert, then stores the new object in it; the hook
//! sits between the two, where EAX is the entry (the id, then the object it held, null for a new id) and EDI the new
//! object. The update map is emptied of the id too: an old object left there would go on being updated, and its
//! next move between sectors (`CSectorMap::Move` 0x5C11D0) would list it again. Each path enters the new object
//! into the update map itself where it belongs there.
#![expect(
    unsafe_code,
    reason = "reads the object map's entry the game passes and calls the game's sector-map and update-map removals"
)]

use eix_engine::game::object::{CLASS_MAGIC_TRAP, EngineObject};
use eix_engine::game::unit::MapObject;
use eix_engine::game::world::{ObjectMap, SECTOR_MAP, SectorMap, UPDATE_MAP};
use eix_engine::hook::{self, Context, Mode};
use eix_sites::Site;

use super::Warnings;
use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// `lea ecx, [esi + 0x12DA0]`, right after each path's find-or-insert on the object map.
const SITES: [Site; 3] = [
    eix_sites::C_WORLD_SERVER_CREATE_OBJECT__2FE,
    eix_sites::C_WORLD_SERVER_CREATE_OBJECT__46B,
    eix_sites::C_WORLD_SERVER_CREATE_OBJECT__8ED,
];
const ORIGINAL: [u8; 6] = [0x8D, 0x8E, 0xA0, 0x2D, 0x01, 0x00];

/// The object an entry of the object map holds: the entry is the id, then the object.
const ENTRY_OBJECT: usize = 4;

static WARNINGS: Warnings = Warnings::new("SectorMapReusedId");

extern "C" fn handler(_: usize, ctx: &mut Context) {
    let entry = ctx.eax as usize;
    let held = core::ptr::with_exposed_provenance::<*mut MapObject>(entry + ENTRY_OBJECT);
    // SAFETY: EAX is the entry the find-or-insert returned, live until the game stores the new object in it.
    let old = unsafe { held.read() };
    let new = core::ptr::with_exposed_provenance_mut::<MapObject>(ctx.edi as usize);
    if old.is_null() || old == new {
        return;
    }
    // SAFETY: the entry starts with its id.
    let id = unsafe { core::ptr::with_exposed_provenance::<i32>(entry).read() };
    // SAFETY: the object map holds a reference to each object it lists, so the old one is live, on the game's
    // thread.
    if unsafe { EngineObject::class_id(old.cast()) } != CLASS_MAGIC_TRAP {
        // SAFETY: the server's map, the live old object, on the game's thread.
        unsafe { SectorMap::remove(SECTOR_MAP.as_ptr(), old) };
    }
    // SAFETY: the server's update map, on the game's thread.
    unsafe { ObjectMap::remove_key(UPDATE_MAP.as_ptr(), id) };
    WARNINGS.warn(|| {
        format!("object {id} filed over another object with its id: the old one left the sector and update maps")
    });
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    SITES
        .iter()
        .enumerate()
        .map(|(i, &site)| {
            Ok(Labelled {
                label: format!("SectorMapReusedId #{i}"),
                write: hook::context_hook(site, &ORIGINAL, Mode::Before, handler, 0)?,
            })
        })
        .collect()
}
