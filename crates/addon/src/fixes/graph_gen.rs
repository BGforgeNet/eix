//! GraphGen builds the AI graph from a graph-free zone load, then loads the zone normally for play.
#![expect(unsafe_code, reason = "calls the game's zone and graph loader")]

use std::cell::Cell;
use std::ffi::{CStr, c_void};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::ops::Range;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use eix_core::ei_plugin::AsiFile;
use eix_core::options::CommandLine;
use eix_engine::game::stream;
use eix_engine::game::world::{SERVER_WORLD, World};
use eix_engine::hook;

use crate::groups::{BuildError, Labelled};
use crate::setup::path;
use crate::{cli, log, setup::Setup};

type NewZone = unsafe extern "thiscall" fn(*mut World, *const u8, *const u8, *const u8) -> i32;
type ReadGraph = unsafe extern "thiscall" fn(*mut World, *const u8, *const u8, *mut c_void) -> i32;

static NEW_ZONE: AtomicUsize = AtomicUsize::new(0);

const GRAPH_BLOCK: u32 = 0x3141_5926;
const BLOCK_HEADER: usize = 8;
const FILE_SHARE_DELETE: u32 = 4;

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
        let result = cli::with_zone_graph(name, |graph, mob_path| {
            // SAFETY: the writer receives the constructed stream after graph serialization.
            let bytes = unsafe { stream::memory_stream_bytes(graph) };
            update_mob(&path(mob_path), &bytes)
        });
        if let Err(error) = result {
            log::warn("graphgen", &error.to_string(), &name.to_string_lossy());
        } else {
            log::info(
                "graphgen",
                "updated the mob's AI graph",
                &name.to_string_lossy(),
            );
        }
    }
    GENERATING.set(false);
    // SAFETY: the game's original arguments still live. The second load uses the normal reader and restores units
    // removed by the generator.
    unsafe { original(world, map, mob, zone) }
}

/// Top-level MOB blocks have a tag and a length that includes their header.
fn graph_block(mob: &[u8]) -> io::Result<Range<usize>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid MOB block length");
    let mut offset = 0;
    let mut graph = None;
    while offset < mob.len() {
        let [a, b, c, d, e, f, g, h, ..] = &mob[offset..] else {
            return Err(invalid());
        };
        let tag = u32::from_le_bytes([*a, *b, *c, *d]);
        let length = u32::from_le_bytes([*e, *f, *g, *h]) as usize;
        if length < BLOCK_HEADER || length > mob.len() - offset {
            return Err(invalid());
        }
        let end = offset + length;
        if tag == GRAPH_BLOCK {
            if graph.is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "duplicate MOB graph block",
                ));
            }
            graph = Some(offset..end);
        }
        offset = end;
    }
    Ok(graph.unwrap_or(offset..offset))
}

fn update_mob(mob: &Path, graph: &[u8]) -> io::Result<()> {
    let length = u32::try_from(graph.len())
        .ok()
        .and_then(|length| length.checked_add(BLOCK_HEADER as u32))
        .filter(|&length| length > BLOCK_HEADER as u32)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid AI graph length"))?;
    let temporary = mob.with_added_extension("eix-graph.tmp");
    // Keep other writers out while allowing the final rename with this handle open.
    // A previous process may have left an incomplete staged file.
    let mut output = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(FILE_SHARE_DELETE)
        .open(&temporary)?;
    let result = (|| {
        let original = fs::read(mob)?;
        let block = graph_block(&original)?;
        output.write_all(&original[..block.start])?;
        output.write_all(&GRAPH_BLOCK.to_le_bytes())?;
        output.write_all(&length.to_le_bytes())?;
        output.write_all(graph)?;
        output.write_all(&original[block.end..])?;
        output.sync_all()?;
        backup_mob(mob, &original)?;
        fs::rename(&temporary, mob)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn backup_mob(mob: &Path, original: &[u8]) -> io::Result<()> {
    let backup = mob.with_added_extension("bak");
    match fs::metadata(&backup) {
        Ok(metadata) if metadata.is_file() => return Ok(()),
        Ok(_) => return Err(io::Error::other("MOB backup path is not a file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    // The staged graph handle serializes updates to both files. Publish a complete, independent backup.
    let temporary = mob.with_added_extension("eix-graph.bak.tmp");
    let result = (|| {
        let mut output = File::create(&temporary)?;
        output.write_all(original)?;
        output.sync_all()?;
        drop(output);
        fs::rename(&temporary, backup)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regenerating_a_mob_preserves_its_data_and_first_backup() {
        let directory = std::env::temp_dir().join(format!("eix-graph-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        let mob = directory.join("sample.mob");
        let backup = mob.with_added_extension("bak");
        let original = [0x00, 0xA0, 0, 0, 9, 0, 0, 0, 0xED];
        fs::write(&mob, original).unwrap();
        fs::create_dir(&backup).unwrap();
        assert!(update_mob(&mob, b"cannot back up").is_err());
        assert_eq!(fs::read(&mob).unwrap(), original);
        fs::remove_dir(&backup).unwrap();

        fs::write(
            mob.with_added_extension("eix-graph.tmp"),
            b"interrupted update",
        )
        .unwrap();
        fs::write(
            mob.with_added_extension("eix-graph.bak.tmp"),
            b"interrupted backup",
        )
        .unwrap();

        update_mob(&mob, b"old graph").unwrap();
        update_mob(&mob, b"replacement graph").unwrap();

        let updated = fs::read(&mob).unwrap();
        let graph = graph_block(&updated).unwrap();
        assert_eq!(&updated[..graph.start], &original);
        assert_eq!(
            &updated[graph.start + BLOCK_HEADER..graph.end],
            b"replacement graph"
        );
        assert_eq!(fs::read(backup).unwrap(), original);

        let invalid = &original[..8];
        fs::write(&mob, invalid).unwrap();
        assert_eq!(
            update_mob(&mob, b"graph").unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(fs::read(&mob).unwrap(), invalid);
        assert!(!mob.with_added_extension("eix-graph.tmp").exists());
        assert!(!mob.with_added_extension("eix-graph.bak.tmp").exists());
        fs::remove_dir_all(directory).unwrap();
    }
}
