//! EI_Plugin commands that run on the game's script thread.
#![expect(
    unsafe_code,
    reason = "queues scripts and spawns units in the game world"
)]

use std::cell::{Cell, RefCell};
use std::ffi::CString;

use eix_engine::float::ftol;
use eix_engine::game::object::{EngineObject, Vector3};
use eix_engine::game::player::{NamedFloatTable, Player, PlayerClient, PlayerServer};
use eix_engine::game::script::{MISSION_SCRIPT, Script, ScriptObjectRef};
use eix_engine::game::world::{CLIENT_WORLD, ClientWorld, SERVER_WORLD, World};
use eix_engine::game::{flow, net};
use eix_engine::hook::{self, Context, Mode};

use super::Call;
use crate::fixes::guest_sync_vars;
use crate::groups::{BuildError, Labelled};
use crate::report;

thread_local! {
    static SAVED_VARS: Cell<[f32; 10]> = const { Cell::new([0.0; 10]) };
    static HIT_CALLBACK: RefCell<Option<CString>> = const { RefCell::new(None) };
    static CALLBACK_OBJECTS: Cell<[Option<ObjectIdentity>; 2]> = const { Cell::new([None; 2]) };
}

#[derive(Clone, Copy)]
struct ObjectIdentity {
    id: i32,
    address: usize,
}

fn fragment(text: &[u8]) -> CString {
    let text: Vec<u8> = text
        .iter()
        .map(|&byte| match byte {
            b'\'' | b'`' => b'"',
            other => other,
        })
        .collect();
    crate::setup::c_string_until_nul(&text)
}

/// The stored callback script: EI_Plugin runs the callback text as `WorldScript(text)`.
fn callback_script(text: &[u8]) -> CString {
    let mut script = b"WorldScript(".to_vec();
    script.extend_from_slice(text);
    script.push(b')');
    fragment(&script)
}

fn server_player(call: &Call) -> *mut Player {
    let number = ftol(f64::from(call.float(0)));
    // SAFETY: this command runs on the game's thread, with the server world constructed.
    unsafe { World::get_player(SERVER_WORLD.as_ptr(), number) }
}

pub(super) fn get_sync_var(call: &Call) -> bool {
    // SAFETY: this command runs on the game's thread with its session globals constructed.
    let hosted = unsafe { net::live_server() }.is_some();
    // SAFETY: as above; the function only reads its client-session global.
    let joined = unsafe { net::is_multiplayer_client() };
    let player = if hosted {
        server_player(call)
    } else if joined {
        // SAFETY: CLIENT_WORLD is the constructed ClientWorld on the game's thread.
        unsafe { (*CLIENT_WORLD.as_ptr().cast::<ClientWorld>()).local }
    } else {
        core::ptr::null_mut()
    };
    let value = if player.is_null() {
        0.0
    } else {
        // SAFETY: the live world player owns the table at this address.
        let variables = unsafe { &raw mut (*player).variables };
        // SAFETY: the table and the script argument both live through the lookup on the game's thread.
        unsafe { NamedFloatTable::lookup(variables, call.string(0)) }
    };
    call.set_float(value);
    true
}

pub(super) fn set_sync_var(call: &Call) -> bool {
    // SAFETY: this command runs on the game's thread with its session globals constructed.
    if unsafe { net::live_server() }.is_none() {
        // SAFETY: the script runs on the game's thread and the session globals are constructed.
        if unsafe { net::is_multiplayer_client() } {
            // SAFETY: CLIENT_WORLD is the live client world on the game's thread.
            let player = unsafe { (*CLIENT_WORLD.as_ptr().cast::<ClientWorld>()).local };
            if !player.is_null() {
                // SAFETY: a guest's live CPlayer stores a CPlayerClient connection at +0x20.
                let client = unsafe { (*player).server }.cast::<PlayerClient>();
                if !client.is_null() {
                    let name = call.string(0);
                    let value = call.float(1);
                    // SAFETY: the guest connection is live on the game's thread.
                    if unsafe { guest_sync_vars::send(client, name, value) } {
                        // The same script can read its own authorized write before the next network update.
                        // SAFETY: this is the live local player on the game's thread.
                        let table = unsafe { &raw mut (*player).variables };
                        // SAFETY: the table and script argument live through the native setter.
                        unsafe { NamedFloatTable::set(table, name, value) };
                        return true;
                    }
                }
            }
        }
        return report::script_error(
            "GSSetSyncVar",
            b"The host has not enabled this guest variable",
        );
    }
    let player = server_player(call);
    if !player.is_null() {
        // SAFETY: the world returned a live player; only the game's thread reads or changes its server half.
        let server = unsafe { (*player).server };
        if !server.is_null() {
            if let Some(capability) = guest_sync_vars::capability(call.string(0)) {
                // SAFETY: the player's live connection sends the capability before the stock variable update.
                unsafe { PlayerServer::send_string_event(server, &capability) };
            }
            // SAFETY: the player's live server half can set the variable and send the normal variable message.
            unsafe { PlayerServer::set_variable(server, call.string(0), call.float(1)) };
            // SAFETY: the server half is still live on the game's thread.
            unsafe { PlayerServer::flush(server) };
        }
    }
    true
}

pub(super) fn add_unit_by_index(call: &Call) -> bool {
    let index = ftol(f64::from(call.float(0))).cast_unsigned();
    let name = CString::new(format!("unit_{index}")).unwrap_or_default();
    let prototype = call.string(0);
    let display_name = call.string(1);
    let position = Vector3 {
        x: call.float(1),
        y: call.float(2),
        z: call.float(3),
    };
    // SAFETY: the game invokes the command from the live world, on its own thread.
    if unsafe {
        World::add_named_unit(
            SERVER_WORLD.as_ptr(),
            &name,
            prototype,
            display_name,
            &position,
        )
    } {
        true
    } else {
        report::script_error("AddUnitToServerByIndex", b"Unknown unit prototype")
    }
}

pub(super) fn invoke_script(call: &Call) -> bool {
    let count = ftol(f64::from(call.float(0)).round());
    if count <= 0 {
        return true;
    }
    let text = fragment(call.string(0).to_bytes());
    for _ in 0..count {
        // SAFETY: the command runs on the game's thread, with its world script constructed.
        if !unsafe { Script::append_text(MISSION_SCRIPT.as_ptr(), &text) } {
            return report::script_error("InvokeScript", b"Script fragment did not compile");
        }
    }
    true
}

pub(super) fn save_vars(_: &Call) -> bool {
    // SAFETY: script commands run on the game's thread with the session globals constructed.
    let values = unsafe { net::live_server() }.map_or([0.0; 10], |server| {
        std::array::from_fn(|index| {
            let name = CString::new(format!("var_{index}")).unwrap_or_default();
            // SAFETY: this is the live server from above and the name lives through the lookup.
            unsafe { net::session_variable(server, &name) }
        })
    });
    SAVED_VARS.set(values);
    // SAFETY: the script runs on the game's thread. The function checks for a live multiplayer client.
    unsafe { flow::return_local_party() };
    true
}

pub(super) fn load_vars(_: &Call) -> bool {
    // SAFETY: script commands run on the game's thread with the session globals constructed.
    if unsafe { net::live_server() }.is_none() {
        return true;
    }
    let commands = SAVED_VARS
        .get()
        .into_iter()
        .enumerate()
        .filter(|(_, value)| value.is_finite())
        .map(|(index, value)| format!("GSSetVar(0,\"var_{index}\",{value})"))
        .collect::<Vec<_>>()
        .join("\n");
    if !commands.is_empty() {
        let script = CString::new(format!("WorldScript({commands})")).unwrap_or_default();
        // SAFETY: the command runs on the game's thread with its world script constructed.
        if !unsafe { Script::append_text(MISSION_SCRIPT.as_ptr(), &script) } {
            return report::script_error("LoadVars", b"Saved variables could not be restored");
        }
    }
    true
}

/// The legacy commands changed an internal list that its gameplay code never used.
pub(super) fn mercenary_command(_: &Call) -> bool {
    true
}

pub(super) fn set_callback(call: &Call) -> bool {
    if ftol(f64::from(call.float(0)).round()) == 0 {
        let text = call.string(0).to_bytes();
        HIT_CALLBACK.replace((!text.is_empty()).then(|| callback_script(text)));
    }
    true
}

pub(super) fn callback_object(call: &Call) -> bool {
    let mut object = core::ptr::null_mut();
    if ftol(f64::from(call.float(0))) == 0 {
        let index = ftol(f64::from(call.float(1))).cast_unsigned() as usize;
        if let Some(identity) = CALLBACK_OBJECTS.get().get(index).copied().flatten() {
            // SAFETY: the command runs with the server world constructed, on the game's thread.
            let current = unsafe { World::find_object(SERVER_WORLD.as_ptr(), identity.id) };
            if current.addr() == identity.address {
                object = current;
            }
        }
    }
    // SAFETY: the evaluator provides the constructed output reference; the object is either live or null.
    unsafe { ScriptObjectRef::assign(call.result_ref(), object) };
    true
}

/// TakeHit is handling a hit on a living unit, about to file it in the world's update map.
extern "C" fn queue_hit_callback(_: usize, ctx: &mut Context) {
    let Some(fragment) = HIT_CALLBACK.with_borrow(Clone::clone) else {
        return;
    };
    CALLBACK_OBJECTS.set([ctx.edi, ctx.stack_word(0).unwrap_or(0)].map(|address| {
        let object = address as *const EngineObject;
        if object.is_null() {
            return None;
        }
        // SAFETY: EDI is the optional attacker and the stack argument is the affected unit, both live here.
        let id = unsafe { (*object).id };
        Some(ObjectIdentity {
            id,
            address: address as usize,
        })
    }));
    // SAFETY: TakeHit runs on the game's thread; the world script and callback string are live.
    unsafe { Script::append_text(MISSION_SCRIPT.as_ptr(), &fragment) };
}

extern "C" fn reset_callback_objects(_: usize, _: &mut Context) {
    CALLBACK_OBJECTS.set([None; 2]);
}

pub(super) fn callback_hooks() -> Result<[Labelled; 2], BuildError> {
    Ok([
        Labelled {
            label: "SetCallback unit hit".to_owned(),
            write: hook::context_hook(
                eix_sites::C_UNIT_SERVER_TAKE_HIT__72,
                &[0xE8, 0x19, 0x96, 0x03, 0x00],
                Mode::After,
                queue_hit_callback,
                0,
            )?,
        },
        Labelled {
            label: "CBGetObjectArg clear old world objects".to_owned(),
            write: hook::context_hook(
                eix_sites::C_WORLD_SERVER_RESET_ZONE__7,
                &[0x64, 0xA1, 0, 0, 0, 0],
                Mode::Before,
                reset_callback_objects,
                0,
            )?,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_text_runs_as_a_world_script_with_double_quotes() {
        assert_eq!(
            callback_script(b"ConsoleString('hit `x`')").as_bytes(),
            b"WorldScript(ConsoleString(\"hit \"x\"\"))"
        );
    }
}
