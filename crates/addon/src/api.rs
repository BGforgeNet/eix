//! Read-only addon identification, available before Apply. Keep in sync with docs/eix.h.
#![expect(
    unsafe_code,
    reason = "EixGetApi needs an unmangled name for GetProcAddress"
)]

use std::ffi::c_char;
use std::mem::offset_of;

#[repr(C)]
struct EixApiV1 {
    api_version: u32,
    size: u32,
    eix_version: extern "C" fn() -> *const c_char,
}

const _: () = {
    assert!(offset_of!(EixApiV1, api_version) == 0);
    assert!(offset_of!(EixApiV1, size) == 4);
    assert!(offset_of!(EixApiV1, eix_version) == 8);
    assert!(size_of::<EixApiV1>() == 12);
};

extern "C" fn eix_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr().cast()
}

static V1: EixApiV1 = EixApiV1 {
    api_version: 1,
    size: 12,
    eix_version,
};

// SAFETY: addon.def reserves this name for the cdecl entry point declared in docs/eix.h.
#[unsafe(no_mangle)]
extern "C" fn EixGetApi(version: u32) -> *const EixApiV1 {
    match version {
        1 => &raw const V1,
        _ => std::ptr::null(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_supported_versions_return_a_table() {
        assert_eq!(EixGetApi(1), &raw const V1);
        assert_eq!(V1.api_version, 1);
        assert_eq!(V1.size, 12);
        for version in [0, 2, u32::MAX] {
            assert!(EixGetApi(version).is_null());
        }
    }
}
