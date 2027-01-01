//! GraphGen builds the AI graph from a graph-free zone load, then loads the zone normally for play.
#![expect(unsafe_code, reason = "calls the game's zone and graph loader")]

use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};

use eix_core::ei_plugin::AsiFile;
use eix_core::options::CommandLine;
use eix_engine::game::world::{SERVER_WORLD, World};
use eix_engine::hook;

use crate::groups::{BuildError, Labelled};
use crate::{cli, log, setup::Setup};

type NewZone = unsafe extern "thiscall" fn(*mut World, *const u8, *const u8, *const u8) -> i32;
type ReadGraph = unsafe extern "thiscall" fn(*mut World, *const u8, *const u8, *mut c_void) -> i32;

static NEW_ZONE: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static GENERATING: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn off(setup: &Setup) -> Option<String> {
    if setup.options.env.command_line == CommandLine::AiGraph {
        return Some("the addon aigraph command controls generation".to_owned());
    }
    if !setup.options.eix.graph_gen {
        return Some("[EIPlugin] GraphGen is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "thiscall" fn new_zone(
    world: *mut World,
    map: *const u8,
    mob: *const u8,
    zone: *const u8,
) -> i32 {
    // SAFETY: this is the trampoline built from NewZone's entry, with its native signature.
    let original = unsafe { hook::as_fn_at::<NewZone>(NEW_ZONE.load(Ordering::Relaxed)) };
    if GENERATING.get() || mob.is_null() || world != SERVER_WORLD.as_ptr() {
        // SAFETY: these are the arguments passed to the game's NewZone entry.
        return unsafe { original(world, map, mob, zone) };
    }
    GENERATING.set(true);
    // SAFETY: the game passed these arguments for this load. The graph reader below lets this pass build from scratch.
    let loaded = unsafe { original(world, map, mob, zone) };
    if loaded != 0 {
        // SAFETY: NewZone receives a NUL-terminated mob name. The successful load leaves its map ready for generation.
        let name = unsafe { CStr::from_ptr(mob.cast()) };
        let status = cli::save_zone_graph(name);
        log::info(
            "graphgen",
            &format!("graph generation returned {status}"),
            &name.to_string_lossy(),
        );
    }
    GENERATING.set(false);
    // SAFETY: the game's original arguments still live. The second load uses the normal reader and restores units
    // removed by the generator.
    unsafe { original(world, map, mob, zone) }
}

extern "thiscall" fn read_graph(
    world: *mut World,
    map: *const u8,
    mob: *const u8,
    graph: *mut c_void,
) -> i32 {
    if GENERATING.get() {
        return 1;
    }
    // SAFETY: ReadAIGraph is a thiscall with three stack arguments. It is the original target of the replaced call.
    let original = unsafe { hook::as_fn::<ReadGraph>(eix_sites::C_WORLD_SERVER_READ_AI_GRAPH) };
    // SAFETY: the caller provided these same arguments for the original reader.
    unsafe { original(world, map, mob, graph) }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (entry, original) = hook::replace_function(
        eix_sites::C_WORLD_SERVER_NEW_ZONE,
        &[
            0x64, 0xA1, 0, 0, 0, 0, 0x6A, 0xFF, 0x68, 0x58, 0x64, 0x72, 0,
        ],
        new_zone as *const () as usize,
    )?;
    let (reader, _) = hook::redirect_call(
        eix_sites::C_WORLD_SERVER_NEW_ZONE__15D,
        [0xE8, 0x5E, 0x0B, 0x00, 0x00],
        read_graph as *const () as usize,
    )?;
    NEW_ZONE.store(original, Ordering::Relaxed);
    Ok(vec![
        Labelled {
            label: "ZoneGraph generate and reload".to_owned(),
            write: entry,
        },
        Labelled {
            label: "ZoneGraph read existing graph".to_owned(),
            write: reader,
        },
    ])
}
