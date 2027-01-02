//! EI_Plugin fixes for faces, the new-hero list, the unit panel's Armor text and monster and animal skin refresh.
#![expect(unsafe_code, reason = "reads the client's live figures and prototypes")]

use core::ffi::{CStr, c_char};

use eix_core::ei_plugin::AsiFile;
use eix_engine::game::database;
use eix_engine::game::unit::{MapObject, UnitPrototype};
use eix_engine::group::SiteWrite;
use eix_engine::hook::{self, Context, Mode};
use eix_sites::{self as sites, Site};

use crate::groups::{BuildError, Labelled, bytes};
use crate::setup::Setup;

pub(super) fn off(setup: &Setup) -> Option<String> {
    if !setup.options.eix.plugin_fixes {
        return Some("[EIPlugin] Fixes is 0".to_owned());
    }
    (setup.ei_plugin != AsiFile::Other).then(|| "external EI_Plugin found".to_owned())
}

extern "C" fn refresh_skins(_: usize, ctx: &mut Context) {
    let unit = ctx.eax as *const MapObject;
    // SAFETY: EAX points to the live unit whose type RefreshSkins just tested.
    if unsafe { (*unit).figure.is_null() } {
        ctx.resume = eix_sites::C_UNIT_CLIENT_SPECIFIC_REFRESH_SKINS__F2;
    }
}

struct Portrait {
    label: &'static str,
    compare: Site,
    expected: &'static [u8],
    female: Site,
    male: Site,
    model_in_ecx: bool,
}

const PORTRAITS: &[Portrait] = &[
    Portrait {
        label: "PluginFixes inventory portrait sex",
        compare: sites::C_ITEM_SCREEN_DRAW_HERO_FACE__D9,
        expected: &[0xBD, 0xC8, 0x08, 0x79, 0, 0x8B, 0xF9, 0x8A, 0x17],
        female: sites::C_ITEM_SCREEN_DRAW_HERO_FACE__141,
        male: sites::C_ITEM_SCREEN_DRAW_HERO_FACE__101,
        model_in_ecx: true,
    },
    Portrait {
        label: "PluginFixes base screen player face sex",
        compare: sites::C_CHAT_WINDOW_SHOW_PLAYERS__267,
        expected: &[0x8A, 0x10, 0x8A, 0xCA, 0x3A, 0x17, 0x75, 0x1C],
        female: sites::C_CHAT_WINDOW_SHOW_PLAYERS__2C5,
        male: sites::C_CHAT_WINDOW_SHOW_PLAYERS__287,
        model_in_ecx: false,
    },
    Portrait {
        label: "PluginFixes party portrait sex",
        compare: sites::C_HUD_PORTRAITS_REBUILD__106,
        expected: &[0xC7, 0x44, 0x24, 0x28, 0xC8, 0x08, 0x79, 0],
        female: sites::C_HUD_PORTRAITS_REBUILD__188,
        male: sites::C_HUD_PORTRAITS_REBUILD__13A,
        model_in_ecx: false,
    },
    Portrait {
        label: "PluginFixes other-player portrait sex",
        compare: sites::C_HUD_PORTRAITS_REBUILD__54F,
        expected: &[0xBF, 0xC8, 0x08, 0x79, 0],
        female: sites::C_HUD_PORTRAITS_REBUILD__5B3,
        male: sites::C_HUD_PORTRAITS_REBUILD__574,
        model_in_ecx: false,
    },
];

extern "C" fn portrait_sex(index: usize, ctx: &mut Context) {
    let portrait = &PORTRAITS[index];
    let model = if portrait.model_in_ecx {
        ctx.ecx
    } else {
        ctx.eax
    };
    // SAFETY: each site is the game's comparison of a terminated model name to a fixed model.
    let female = unsafe { model_has_marker(model, b"f") };
    ctx.resume = if female {
        portrait.female
    } else {
        portrait.male
    };
}

extern "C" fn creation_model_sex(_: usize, ctx: &mut Context) {
    // SAFETY: the comparison in the hero creation loop receives a live CString's characters in ECX.
    let female = unsafe { model_has_marker(ctx.ecx, b"fe") };
    ctx.resume = if female {
        sites::C_MP_HERO_SCREEN_CREATE__E95
    } else {
        sites::C_MP_HERO_SCREEN_CREATE__D2B
    };
}

// SAFETY: A nonzero address must point to a live, NUL-terminated game model name.
unsafe fn model_has_marker(address: u32, marker: &[u8]) -> bool {
    if address == 0 {
        return false;
    }
    // SAFETY: the caller guarantees the string is valid throughout the call.
    let name = unsafe { CStr::from_ptr(address as *const c_char) }.to_bytes();
    name.get(4..)
        .is_some_and(|suffix| suffix.starts_with(marker))
}

// SAFETY: The lookup result slot and the unit database must be live on the game's thread.
unsafe fn portrait_prototype(slot: u32) -> *const UnitPrototype {
    // SAFETY: the slot contains the unit database's lookup result, possibly null.
    let prototype = unsafe { (slot as *const *const UnitPrototype).read() };
    if prototype.is_null() {
        // SAFETY: the caller guarantees the live database.
        unsafe { database::fallback_portrait_prototype() }
    } else {
        prototype
    }
}

extern "C" fn chat_prototype(_: usize, ctx: &mut Context) {
    // SAFETY: the chat's just-completed lookup left its result slot in ESI.
    let prototype = unsafe { portrait_prototype(ctx.esi) };
    if prototype.is_null() {
        ctx.esi = ctx.stack_word(0x30 / 4).unwrap_or(ctx.esi);
        ctx.resume = sites::C_CHAT_WINDOW_SHOW_PLAYERS__364;
    } else {
        // SAFETY: the lookup or fallback returned a live prototype record.
        ctx.ebp = unsafe { (*prototype).model.chars } as u32;
        ctx.esi = prototype as u32;
    }
}

extern "C" fn hud_prototype(_: usize, ctx: &mut Context) {
    // SAFETY: the HUD's just-completed lookup left its result slot in EDI.
    let prototype = unsafe { portrait_prototype(ctx.edi) };
    if prototype.is_null() {
        ctx.ebx = ctx.stack_word(0x28 / 4).unwrap_or(ctx.ebx);
        ctx.edi = 0;
        ctx.resume = sites::C_HUD_PORTRAITS_REBUILD__6D1;
    } else {
        ctx.edi = prototype as u32;
        ctx.set_stack_word(0x34 / 4, ctx.edi);
    }
}

pub(super) fn build(_: &Setup) -> Result<Vec<Labelled>, BuildError> {
    let mut writes = vec![
        bytes(
            "PluginFixes decimal unit armor",
            eix_sites::ITEM_DAMAGE_LISTS__61,
            &[0x74, 0x1E],
            &[0xEB, 0x1E],
        )?,
        Labelled {
            label: "PluginFixes refresh monster and animal skins".to_owned(),
            write: hook::context_hook(
                eix_sites::C_UNIT_CLIENT_SPECIFIC_REFRESH_SKINS__32,
                &[0x0F, 0x85, 0xBA, 0, 0, 0],
                Mode::Drop,
                refresh_skins,
                0,
            )?,
        },
        Labelled {
            label: "PluginFixes new hero list by model sex".to_owned(),
            write: hook::context_hook(
                sites::C_MP_HERO_SCREEN_CREATE__D15,
                &[
                    0x68, 0xC8, 0x08, 0x79, 0, 0x51, 0xE8, 0xA7, 0x3B, 0x0D, 0, 0x83, 0xC4, 8,
                    0x85, 0xC0, 0x0F, 0x85, 0x50, 0x01, 0, 0,
                ],
                Mode::Drop,
                creation_model_sex,
                0,
            )?,
        },
        Labelled {
            label: "PluginFixes new hero list skip second model test".to_owned(),
            write: SiteWrite::jmp(
                sites::C_MP_HERO_SCREEN_CREATE__E7B,
                &[
                    0x8B, 0x44, 0x24, 0x28, 0x68, 0xA4, 0x2E, 0x79, 0, 0x50, 0xE8, 0x3D, 0x3A,
                    0x0D, 0, 0x83, 0xC4, 8, 0x85, 0xC0, 0x0F, 0x85, 0x4F, 0x01, 0, 0,
                ],
                sites::C_MP_HERO_SCREEN_CREATE__FE4.ru(),
            )?,
        },
        Labelled {
            label: "PluginFixes base screen player face fallback".to_owned(),
            write: hook::context_hook(
                sites::C_CHAT_WINDOW_SHOW_PLAYERS__1F7,
                &[0x8B, 0x36, 0x8B, 0x6E, 0x04],
                Mode::Drop,
                chat_prototype,
                0,
            )?,
        },
        Labelled {
            label: "PluginFixes party bar face fallback".to_owned(),
            write: hook::context_hook(
                sites::C_HUD_PORTRAITS_REBUILD__4B7,
                &[0x8B, 0x3F, 0x89, 0x7C, 0x24, 0x34],
                Mode::Drop,
                hud_prototype,
                0,
            )?,
        },
    ];
    for (index, portrait) in PORTRAITS.iter().enumerate() {
        writes.push(Labelled {
            label: portrait.label.to_owned(),
            write: hook::context_hook(
                portrait.compare,
                portrait.expected,
                Mode::Drop,
                portrait_sex,
                index,
            )?,
        });
    }
    Ok(writes)
}
