//! The network game: its sessions, as far as the addon's reports reach them, and the delta streams objects write
//! their network state to and read it from (`DeltaField`).
//!
//! Names follow ei-rebuild.
#![expect(
    unsafe_code,
    reason = "calls into game.exe's session and network state code"
)]

use core::ffi::{CStr, c_char, c_void};
use core::mem::offset_of;

use eix_sites::Site;

use super::{Global, code};

/// The game server (`g_gameServer`), a counted pointer, null when there is none.
pub const GAME_SERVER: Global<*mut c_void> = Global::at(eix_sites::G_GAME_SERVER);

/// An IPv4 socket address as the game's networking calls pass it.
#[repr(C, align(4))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct V4Address {
    family: u16,
    /// UDP or TCP port in network byte order.
    pub port: [u8; 2],
    /// The bytes of the IPv4 address.
    pub ip: [u8; 4],
    padding: [u8; 8],
}

const _: () = {
    assert!(offset_of!(V4Address, family) == 0);
    assert!(offset_of!(V4Address, port) == 2);
    assert!(offset_of!(V4Address, ip) == 4);
    assert!(offset_of!(V4Address, padding) == 8);
    assert!(size_of::<V4Address>() == 16);
};

impl V4Address {
    /// An IPv4 address for the game's Winsock calls.
    pub const fn new(ip: [u8; 4], port: u16) -> Self {
        Self {
            family: 2,
            port: port.to_be_bytes(),
            ip,
            padding: [0; 8],
        }
    }

    /// Compares the socket endpoint without considering padding.
    pub fn same_endpoint(&self, other: &Self) -> bool {
        self.family == other.family && self.port == other.port && self.ip == other.ip
    }
}

/// The byte buffer used by `SocketDriver::SendTo` at 0x440B90.
#[repr(C)]
#[derive(Debug)]
pub struct SendBuffer {
    vtable: *const c_void,
    begin: *const u8,
    write_position: *const u8,
    limit: *const u8,
    written_end: *const u8,
    block_offset: usize,
}

const _: () = {
    assert!(offset_of!(SendBuffer, vtable) == 0);
    assert!(offset_of!(SendBuffer, begin) == 4);
    assert!(offset_of!(SendBuffer, write_position) == 8);
    assert!(offset_of!(SendBuffer, limit) == 12);
    assert!(offset_of!(SendBuffer, written_end) == 16);
    assert!(offset_of!(SendBuffer, block_offset) == 20);
};

type SendTo = unsafe extern "thiscall" fn(*mut c_void, *const V4Address, *mut SendBuffer) -> u8;

#[repr(C)]
struct BindingNode {
    next: *const Self,
    _previous: *const Self,
    binding: *const Binding,
}

#[repr(C)]
struct Binding {
    _header: [u8; 12],
    login: *const LoginName,
}

#[repr(C)]
struct LoginName {
    _header: [u8; 12],
    name: *const c_char,
}

#[repr(C)]
struct ServerMasterBindings {
    _header: [u8; 0x25A4],
    end: *const BindingNode,
}

const _: () = {
    assert!(offset_of!(BindingNode, next) == 0);
    assert!(offset_of!(BindingNode, _previous) == 4);
    assert!(offset_of!(BindingNode, binding) == 8);
    assert!(offset_of!(Binding, _header) == 0);
    assert!(offset_of!(Binding, login) == 12);
    assert!(offset_of!(LoginName, _header) == 0);
    assert!(offset_of!(LoginName, name) == 12);
    assert!(offset_of!(ServerMasterBindings, _header) == 0);
    assert!(offset_of!(ServerMasterBindings, end) == 0x25A4);
};

/// Mirrors the serialized master announcement on the game's socket, with the alternate master's binding extension.
///
/// # Safety
/// `socket` and `packet` must be the live arguments of AnnounceToMaster's SendTo, on the game's thread, and
/// `server` the live ServerSession containing the bindings listed in the advertisement.
pub unsafe fn send_second_master_announcement(
    socket: *mut c_void,
    packet: *const SendBuffer,
    server: *const c_void,
    address: &V4Address,
) {
    // SAFETY: the caller guarantees these live, initialized game objects.
    let packet = unsafe { &*packet };
    // SAFETY: the caller guarantees a live server with this binding list layout.
    let end = unsafe { (*server.cast::<ServerMasterBindings>()).end };
    if end.is_null() || packet.begin.is_null() {
        return;
    }
    let Some(size) = packet
        .write_position
        .max(packet.written_end)
        .addr()
        .checked_sub(packet.begin.addr())
        .and_then(|written| written.checked_add(packet.block_offset))
        .filter(|&size| size <= 2048)
    else {
        return;
    };
    // SAFETY: AnnounceToMaster's live buffer owns the serialized bytes of the length used by SendTo.
    let mut bytes = unsafe { core::slice::from_raw_parts(packet.begin, size) }.to_vec();
    bytes.extend_from_slice(&0xDEAD_BEEF_u32.to_le_bytes());
    let count_at = bytes.len();
    bytes.push(0);
    // SAFETY: the sentinel is non-null and belongs to the live binding list.
    let mut node = unsafe { (*end).next };
    let mut count = 0u8;
    while node != end {
        let Some(next_count) = count.checked_add(1) else {
            return;
        };
        // SAFETY: a node in the live, unchanged binding list has an initialized binding.
        let binding = unsafe { (*node).binding };
        // SAFETY: the live binding holds its login for the duration of the send.
        let login = unsafe { (*binding).login };
        // SAFETY: the live login owns the game's player-name string.
        let name = unsafe { (*login).name };
        // SAFETY: a registered binding has a NUL-terminated player name.
        let name = unsafe { CStr::from_ptr(name) }.to_bytes_with_nul();
        let Ok(len) = u8::try_from(name.len()) else {
            return;
        };
        bytes.push(len);
        bytes.extend_from_slice(name);
        count = next_count;
        // SAFETY: the current live list node points to the next node or its sentinel.
        node = unsafe { (*node).next };
    }
    bytes[count_at] = count;
    // SAFETY: the caller guarantees the live game socket and thread.
    unsafe { send_bytes(socket, address, &bytes) };
}

// SAFETY: socket must be a live game SocketDriver and this must run on the game's thread.
unsafe fn send_bytes(socket: *mut c_void, address: &V4Address, bytes: &[u8]) {
    let mut packet = SendBuffer {
        vtable: core::ptr::null(),
        begin: bytes.as_ptr(),
        write_position: bytes.as_ptr_range().end,
        limit: bytes.as_ptr_range().end,
        written_end: bytes.as_ptr_range().end,
        block_offset: 0,
    };
    // SAFETY: 0x440B90 reads only the fields of SendBuffer and returns Boolean in AL.
    let send_to = unsafe { code::<SendTo>(eix_sites::SOCKET_DRIVER_SEND_TO) };
    // SAFETY: the wrapper is called on the game's thread with AnnounceToMaster's socket. The packet and address
    // are alive across the synchronous send, which neither calls the buffer's vtable nor retains it.
    unsafe { send_to(socket, address, &raw mut packet) };
}

/// Whether this game is a network client: `IsMultiplayerClient` 0x57F440, true when the game client is set and bit 31
/// of its +4 word is clear. It reads no register, so the caller's `ecx` does not matter.
///
/// # Safety
/// The process must be a supported game.exe, on the game's thread.
pub unsafe fn is_multiplayer_client() -> bool {
    // SAFETY: 0x57F440 takes no arguments and returns 0 or 1 in eax (plain `ret`).
    let f = unsafe { code::<unsafe extern "C" fn() -> u32>(eix_sites::TEXT_57F440) };
    // SAFETY: the caller guarantees the build and the thread; the function only reads the client global.
    unsafe { f() != 0 }
}

/// The live server session of a hosted network game, or `None`: [`GAME_SERVER`] when it is set and bit 31 of its +4
/// word is clear (a set bit marks a detached session).
///
/// # Safety
/// The process must be a supported game.exe.
pub unsafe fn live_server() -> Option<*mut c_void> {
    // SAFETY: the caller guarantees the build; the global holds the server session or null.
    let server = unsafe { GAME_SERVER.read() };
    // SAFETY: a non-null `g_gameServer` is a session object.
    (!server.is_null() && unsafe { session_word(server) } >> 31 == 0).then_some(server)
}

/// The +4 word of the session at `session`; [`is_multiplayer_client`] ignores a client whose bit 31 is set.
///
/// # Safety
/// `session` must be a live session object of a supported game.exe, on the game's thread.
pub unsafe fn session_word(session: *const c_void) -> u32 {
    let word = session.cast::<u32>().wrapping_add(1);
    // SAFETY: the caller guarantees a live session, whose second word 0x57F440 reads the same way.
    unsafe { word.read() }
}

/// Sends `text` to every player of the game `server` runs: `ServerSession::Announce` 0x41A310 (thiscall, `ret 8`;
/// the second argument 0 as the addon passes it).
///
/// # Safety
/// `server` must be the live [`GAME_SERVER`], on the game's thread.
pub unsafe fn announce(server: *mut c_void, text: &CStr) {
    // SAFETY: 0x41A310 is `void __thiscall ServerSession::Announce(const char*, int)`.
    let f = unsafe {
        code::<unsafe extern "thiscall" fn(*mut c_void, *const u8, u32)>(
            eix_sites::SERVER_SESSION_ANNOUNCE,
        )
    };
    // SAFETY: the caller guarantees the server and the thread; `text` is NUL-terminated and outlives the call.
    unsafe { f(server, text.as_ptr().cast(), 0) }
}

/// Byte range consumed by the server's variable lookup.
#[repr(C)]
struct VariableName {
    begin: *const u8,
    end: *const u8,
}

const _: () = {
    assert!(offset_of!(VariableName, begin) == 0);
    assert!(offset_of!(VariableName, end) == 4);
};

/// Looks up a variable of the hosted session, with the game's default for an unknown name.
///
/// # Safety
/// `server` must be the live game server, on the game's thread.
pub unsafe fn session_variable(server: *mut c_void, name: &CStr) -> f32 {
    let bytes = name.to_bytes();
    let range = VariableName {
        begin: bytes.as_ptr(),
        end: bytes.as_ptr().wrapping_add(bytes.len()),
    };
    // SAFETY: GetVariable takes a reference to the name range and returns a float in ST0.
    let get = unsafe {
        code::<unsafe extern "thiscall" fn(*mut c_void, *const VariableName) -> f32>(
            eix_sites::SERVER_SESSION_GET_VARIABLE,
        )
    };
    // SAFETY: the caller guarantees the session and thread, and the name range lives through the call.
    unsafe { get(server, &raw const range) }
}

/// A delta stream; only the game makes one, and its layout stays the game's.
#[derive(Debug)]
pub enum DeltaStream {}

/// The stream functions that take a field and its size: thiscall, `ret 8`.
type FieldCall = unsafe extern "thiscall" fn(*mut DeltaStream, *mut c_void, u32);

/// Calls the field function at `address`.
///
/// # Safety
/// `address` must be one of the functions below, `stream` a live stream of the kind it takes, `field` `size` bytes
/// of live memory, on the game's thread.
unsafe fn field_call(address: Site, stream: *mut DeltaStream, field: *mut c_void, size: u32) {
    // SAFETY: the caller names one of the `FieldCall` functions.
    let f = unsafe { code::<FieldCall>(address) };
    // SAFETY: the caller guarantees the stream, the field and the thread.
    unsafe { f(stream, field, size) }
}

impl DeltaStream {
    /// Writes `size` bytes of `field` into the open field group, as changed since the last write:
    /// `DeltaField::WriteDelta` 0x47DCA0 (`CUnit::WriteNetState` writes the animation entries with it, 0x52EE71).
    ///
    /// # Safety
    /// `this` must be a live writing stream of a supported game.exe with a field group open, `field` `size` bytes of
    /// live memory, on the game's thread.
    pub unsafe fn write_delta(this: *mut Self, field: *mut c_void, size: u32) {
        // SAFETY: passed on to the caller.
        unsafe { field_call(eix_sites::DELTA_FIELD_WRITE_DELTA, this, field, size) }
    }

    /// Closes the open field group: `DeltaField::EndField` 0x47DC20 (thiscall, no arguments, plain `ret`).
    ///
    /// # Safety
    /// `this` must be a live writing stream of a supported game.exe with a field group open, on the game's thread.
    pub unsafe fn end_field(this: *mut Self) -> u32 {
        // SAFETY: 0x47DC20 is a thiscall without stack arguments.
        let f = unsafe {
            code::<unsafe extern "thiscall" fn(*mut Self) -> u32>(eix_sites::DELTA_FIELD_END_FIELD)
        };
        // SAFETY: the caller guarantees the stream and the thread.
        unsafe { f(this) }
    }

    /// Reads `size` bytes into `field` when the writer sent them: `DeltaField::ReadDelta` 0x47E000
    /// (`CUnit::ReadNetState` reads the animation entries with it, 0x52F3A4).
    ///
    /// # Safety
    /// `this` must be a live reading stream of a supported game.exe, `field` `size` bytes of live memory, on the game's
    /// thread.
    pub unsafe fn read_delta(this: *mut Self, field: *mut c_void, size: u32) {
        // SAFETY: passed on to the caller.
        unsafe { field_call(eix_sites::DELTA_FIELD_READ_DELTA, this, field, size) }
    }

    /// Writes `size` bytes of `field` unconditionally: `DeltaField::WriteBoth` 0x47E140 (`MapObjectWriteNetState`
    /// writes each effect record's fields with it, 0x50EBD8).
    ///
    /// # Safety
    /// As for [`write_delta`](Self::write_delta).
    pub unsafe fn write_both(this: *mut Self, field: *mut c_void, size: u32) {
        // SAFETY: passed on to the caller.
        unsafe { field_call(eix_sites::DELTA_FIELD_WRITE_BOTH, this, field, size) }
    }

    /// Reads `size` bytes into `field`: `DeltaField::ReadRaw` 0x47E170, the reader of [`write_both`](Self::write_both)'s
    /// fields (`CMapObject::ReadNetState` 0x50EF65).
    ///
    /// # Safety
    /// As for [`read_delta`](Self::read_delta).
    pub unsafe fn read_raw(this: *mut Self, field: *mut c_void, size: u32) {
        // SAFETY: passed on to the caller.
        unsafe { field_call(eix_sites::DELTA_FIELD_READ_RAW, this, field, size) }
    }
}
