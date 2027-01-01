//! The hosted game's player-versus-player damage, looting and object synchronization rules.
#![expect(unsafe_code, reason = "reads the server's live player and unit tables")]

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::object::{CLASS_UNIT, EngineObject};
use eix_engine::game::player::Player;
use eix_engine::game::stl::HashTable;
use eix_engine::game::unit::{Unit, UnitServer};
use eix_engine::group::SiteWrite;
use eix_engine::hook::{self, Context, Mode};
use eix_sites as sites;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

pub(super) fn off(setup: &Setup) -> Option<String> {
    if !setup.options.eix.player_killing {
        return Some("[EIPlugin] PK is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "C" fn sync_object(_: usize, ctx: &mut Context) {
    let object = ctx.esi as *mut EngineObject;
    // SAFETY: SyncPlayer has selected a live map object from its object table.
    if unsafe { EngineObject::class_id(object) } != CLASS_UNIT {
        ctx.resume = sites::C_WORLD_SERVER_SYNC_PLAYER__406;
        return;
    }
    let unit = object.cast::<Unit>();
    // SAFETY: the class id establishes that the map object is a unit.
    if unsafe { (*unit).player.is_null() } {
        ctx.resume = sites::C_WORLD_SERVER_SYNC_PLAYER__406;
        return;
    }

    ctx.resume = sites::C_WORLD_SERVER_SYNC_PLAYER__40B;
    let Some(player) = ctx.stack_at(ctx.ebp as usize + 8) else {
        return;
    };
    let player = player as *const Player;
    // SAFETY: the first argument of SyncPlayer is the live destination player.
    let units = unsafe { &raw const (*player).units };
    let mut visible = false;
    let mut visit = |node: *mut eix_engine::game::player::UnitMapNode| {
        // SAFETY: each node is live during the read-only walk.
        let observer = unsafe { (*node).unit };
        if visible || observer.is_null() {
            return;
        }
        if observer == unit {
            visible = true;
            return;
        }
        // SAFETY: the unit belongs to the player in the live server world.
        let controller = unsafe { (*observer).controller }.cast::<UnitServer>();
        // SAFETY: the server unit's controller, if present, is live during synchronization.
        if let Some(controller) = unsafe { controller.as_ref() } {
            // SAFETY: the controller's contact lists are live and unchanged during this callback.
            visible = unsafe { controller.brain.tracks_pvp_contact(unit) };
        }
    };
    // SAFETY: the table belongs to the live destination player and the callback only reads it.
    unsafe { HashTable::for_each(units, &mut visit) };
    if visible {
        ctx.resume = sites::C_WORLD_SERVER_SYNC_PLAYER__406;
    }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let mut writes = vec![
        Labelled {
            label: "PlayerKilling allow damage between players".to_owned(),
            // Skip the owner comparison after TakeHit has checked the victim's god mode.
            write: SiteWrite::jmp(
                sites::C_UNIT_SERVER_TAKE_HIT__214,
                &[0x8B, 0x4D, 0x10, 0x85, 0xC9, 0x74, 0x12],
                sites::C_UNIT_SERVER_TAKE_HIT__22D.ru(),
            )?,
        },
        Labelled {
            label: "PlayerKilling keep each party's hero group".to_owned(),
            write: SiteWrite::jmp(
                sites::C_WORLD_SERVER_UPDATE__2D4,
                &[0x8B, 0x17, 0x8B, 0xCF, 0xFF, 0x52, 0x50],
                sites::C_WORLD_SERVER_UPDATE__3EB.ru(),
            )?,
        },
        Labelled {
            label: "PlayerKilling use per-player object synchronization".to_owned(),
            write: SiteWrite::nop(
                sites::C_WORLD_SERVER_SYNC_PLAYER__369,
                &[0x0F, 0x85, 0xF3, 0x00, 0, 0],
            ),
        },
        Labelled {
            label: "PlayerKilling synchronize owned or discovered units".to_owned(),
            write: hook::context_hook(
                sites::C_WORLD_SERVER_SYNC_PLAYER__3EB,
                &[0x75, 0x19, 0x8B, 0x06, 0x8B, 0xCE],
                Mode::Drop,
                sync_object,
                0,
            )?,
        },
    ];
    let unlock = sites::C_UNIT_SERVER_EXECUTE_ORDER__86;
    let loot = sites::C_UNIT_SERVER_EXECUTE_ORDER__90;
    let original = [0x0F, 0x85, 0x07, 0x02, 0, 0];
    let offset = loot.ru() - unlock.ru();
    // UnlockCorpses already removes this branch if its wider write succeeded.
    let already_nopped = crate::groups::applied_write(unlock)
        .is_some_and(|bytes| bytes.get(offset..offset + original.len()) == Some(&[0x90; 6]));
    if !already_nopped {
        writes.push(Labelled {
            label: "PlayerKilling allow looting across parties".to_owned(),
            write: SiteWrite::nop(loot, &original),
        });
    }
    Ok(writes)
}
