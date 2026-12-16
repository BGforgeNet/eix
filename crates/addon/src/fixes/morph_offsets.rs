//! MorphOffsets: rebuilding a unit's transforms can copy a track's working offsets into the part before
//! the first animation update. Start each fresh buffer at the base shape. A resize within capacity only
//! changes the count, so initialise the spare vertices too and leave evaluated offsets alone.
#![expect(
    unsafe_code,
    reason = "call the game's allocators and initialise their fresh blocks"
)]

use eix_engine::game::mfc;
use eix_engine::hook;

use crate::groups::{BuildError, Labelled};
use crate::setup::Setup;

const FIRST: [u8; 5] = [0xE8, 0x97, 0x59, 0x1F, 0x00];
const GROW: [u8; 5] = [0xE8, 0xAA, 0x7F, 0xF4, 0xFF];

/// The block must be null or freshly allocated for at least `count` elements.
unsafe fn zeroed<T>(block: *mut T, count: usize) -> *mut T {
    if !block.is_null() {
        // SAFETY: the allocator gave us exclusive, aligned storage for count elements, still uninitialised.
        unsafe { block.write_bytes(0, count) };
    }
    block
}

/// Track::Load aligns the raw block and writes the back pointer after this call.
unsafe extern "C" fn first(bytes: usize) -> *mut u8 {
    // SAFETY: installed only in a supported game. The game retains ownership and frees with delete.
    let raw = unsafe { mfc::new(bytes) };
    // SAFETY: the exact size requested from operator new, or null.
    unsafe { zeroed(raw.cast(), bytes) }
}

type Offset = [f32; 3];
type Allocate = unsafe extern "fastcall" fn(usize) -> *mut Offset;

/// Growth passes capacity in ECX and receives an aligned pointer with the back pointer already in place.
unsafe extern "fastcall" fn grow(capacity: usize) -> *mut Offset {
    // SAFETY: the checked call targets the game's single-argument ECX allocator.
    let alloc: Allocate = unsafe { hook::as_fn(eix_sites::ALLOC_ALIGNED_VECTORS) };
    // SAFETY: forward Track::Load's original capacity unchanged.
    let offsets = unsafe { alloc(capacity) };
    // The game's 32-bit allocation size includes 36 bytes of overhead. If it wrapped on malformed
    // input, the returned block cannot hold this many offsets.
    if capacity > (usize::MAX - 36) / size_of::<Offset>() {
        return offsets;
    }
    // SAFETY: the allocator reserves capacity vectors plus 36 bytes for alignment and the back pointer.
    unsafe { zeroed(offsets, capacity) }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let (initial, _) = hook::redirect_call(
        eix_sites::TRACK_LOAD__123,
        FIRST,
        first as *const () as usize,
    )?;
    let (growth, _) =
        hook::redirect_call(eix_sites::TRACK_LOAD__181, GROW, grow as *const () as usize)?;
    Ok(vec![
        Labelled {
            label: "MorphOffsets first allocation".to_owned(),
            write: initial,
        },
        Labelled {
            label: "MorphOffsets growth".to_owned(),
            write: growth,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_load_calls_target_the_expected_allocators_in_ru_and_en_de() {
        use eix_sites::Build;

        let writes = build(&Setup::default()).unwrap();
        assert_eq!(writes.len(), 2);
        // EN/DE moves operator new down by 64 bytes. Both call sites and the aligned allocator stay put.
        let en_first = [0xE8, 0x57, 0x59, 0x1F, 0x00];
        for (entry, target, en) in [
            (&writes[0], eix_sites::OPERATOR_NEW, en_first),
            (&writes[1], eix_sites::ALLOC_ALIGNED_VECTORS, GROW),
        ] {
            let site = entry.write.site();
            for (build, bytes) in [
                (Build::Ru106, entry.write.expected()),
                (Build::En106, &en[..]),
            ] {
                assert_eq!(bytes[0], 0xE8);
                let rel = i32::from_le_bytes(bytes[1..].try_into().unwrap());
                let dest = (site.in_build(build) + 5).wrapping_add_signed(rel as isize);
                assert_eq!(dest, target.in_build(build), "{build:?} at {site:?}");
            }
        }
    }

    #[test]
    fn stale_offsets_are_zero_before_evaluation() {
        let mut raw = [0xffu8; 49 * 12 + 36];
        let ptr = raw.as_mut_ptr();
        // SAFETY: the full raw block, including alignment space.
        assert_eq!(unsafe { zeroed(ptr, raw.len()) }, ptr);
        assert_eq!(raw, [0; 49 * 12 + 36]);

        // Growth from 49 to 50 reserves 55 vertices. Guard both ends, including the allocator's header.
        let mut block = [[f32::NAN; 3]; 57];
        let offsets = block[1..56].as_mut_ptr();
        // SAFETY: the middle 55 vectors are writable and exclusive.
        assert_eq!(unsafe { zeroed(offsets, 55) }, offsets);
        assert_eq!(block[1..56], [[0.0; 3]; 55]);
        assert!(block[0][2].is_nan());
        assert!(block[56][0].is_nan());
    }
}
