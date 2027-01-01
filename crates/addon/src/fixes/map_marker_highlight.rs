//! MapMarkerHighlight: on Gipat, a hovered link marker (a brief zone shown over its host game zone, such as the
//! village) lights its host zone only where the host shows the link as its own, as a hovered zone does.
//! `CGlobalMap::SelectZone` 0x630860 groups the two on Gipat only (the map's flag at +0x278): a hovered zone takes the
//! link its record names (+0x4, -1 unless the map was built with the zone cleared: 0x62DE93), but a hovered link took
//! its host zone whatever the host's record said (0x630892). A host not cleared, as a mod that opens a zone again
//! leaves it, has a marker of its own: it lit with the link, though pointing at it lit it alone.
//!
//! The hook replaces the host lookup: the original reads the link's host into EAX, and the handler turns a host whose
//! record names no link into -1, which the game's own test that follows skips.
#![expect(
    unsafe_code,
    reason = "reads the global map's zone records while SelectZone runs"
)]

use eix_engine::hook::{self, Context, Mode};
use eix_sites::Site;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

/// `lea eax, [eax+eax*2]; mov eax, [edx+eax*8]`: the link's host zone from the links array.
const SITE: Site = eix_sites::C_GLOBAL_MAP_SELECT_ZONE__32;
const ORIGINAL: [u8; 6] = [0x8D, 0x04, 0x40, 0x8B, 0x04, 0xC2];

/// A zone's record in the global map: its state (0 hidden, 1 open, 2 cleared) and the link it shows as its own, or -1.
/// `SelectZone` reads the state in its marker loop (0x6308F5) and the link in its zone branch (0x6308BD), 16 bytes
/// apart (0x6308BA).
#[repr(C)]
struct ZoneRecord {
    state: i32,
    link: i32,
    _unknown8: [u32; 2],
}

/// The parts of `CGlobalMap` the handler reads: the zone count `SelectZone`'s marker loop runs to (0x6308C9) and the
/// zone records (0x6308B4).
#[repr(C)]
struct GlobalMap {
    _unknown0: [u8; 0x164],
    zone_count: i32,
    _unknown168: [u8; 0x28],
    zones: *const ZoneRecord,
}

const _: () = {
    assert!(core::mem::size_of::<ZoneRecord>() == 0x10);
    assert!(core::mem::offset_of!(ZoneRecord, state) == 0x0);
    assert!(core::mem::offset_of!(ZoneRecord, link) == 0x4);
    assert!(core::mem::offset_of!(ZoneRecord, _unknown8) == 0x8);
    assert!(core::mem::offset_of!(GlobalMap, _unknown0) == 0x0);
    assert!(core::mem::offset_of!(GlobalMap, zone_count) == 0x164);
    assert!(core::mem::offset_of!(GlobalMap, _unknown168) == 0x168);
    assert!(core::mem::offset_of!(GlobalMap, zones) == 0x190);
};

/// The zone a hovered link lights with it: `host`, where its record names a link, else -1. A negative `host` stays,
/// for the game's own test.
fn grouped(zones: &[ZoneRecord], host: i32) -> i32 {
    if host < 0 {
        return host;
    }
    match usize::try_from(host).ok().and_then(|i| zones.get(i)) {
        Some(record) if record.link >= 0 => host,
        _ => -1,
    }
}

extern "C" fn handler(_: usize, ctx: &mut Context) {
    let map = core::ptr::with_exposed_provenance::<GlobalMap>(ctx.ecx as usize);
    // SAFETY: ECX is the global map `SelectZone` runs on, on the game's thread.
    let map = unsafe { &*map };
    let (zones, count) = (map.zones, map.zone_count);
    let zones: &[ZoneRecord] = match usize::try_from(count) {
        // SAFETY: the map's zone records, `count` of them, which its marker loop reads next.
        Ok(n) if n > 0 && !zones.is_null() => unsafe { core::slice::from_raw_parts(zones, n) },
        _ => &[],
    };
    ctx.eax = grouped(zones, ctx.eax.cast_signed()).cast_unsigned();
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    // Before: the original's lookup runs first, then the handler judges its result.
    Ok(vec![Labelled {
        label: "MapMarkerHighlight #0".to_owned(),
        write: hook::context_hook(SITE, &ORIGINAL, Mode::Before, handler, 0)?,
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn zone(state: i32, link: i32) -> ZoneRecord {
        ZoneRecord {
            state,
            link,
            _unknown8: [0; 2],
        }
    }

    #[test]
    fn a_host_that_shows_the_link_stays() {
        assert_eq!(grouped(&[zone(1, -1), zone(2, 0)], 1), 1);
    }

    #[test]
    fn a_host_without_the_link_lights_alone() {
        assert_eq!(grouped(&[zone(1, -1), zone(1, -1)], 1), -1);
    }

    #[test]
    fn a_host_out_of_range_lights_nothing() {
        assert_eq!(grouped(&[zone(2, 0)], 1), -1);
    }

    #[test]
    fn no_host_stays_for_the_game() {
        assert_eq!(grouped(&[zone(2, 0)], -1), -1);
    }
}
