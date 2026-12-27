//! Reads of the game's memory that fail instead of faulting (as in the Vicky mod's playermodel.rs).

#[cfg(windows)]
use std::ffi::c_void;

#[cfg(windows)]
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
#[cfg(windows)]
use windows_sys::Win32::System::Threading::GetCurrentProcess;

#[cfg(windows)]
pub fn bytes(address: usize, out: &mut [u8]) -> bool {
    if address < 0x1_0000 {
        return false;
    }
    let mut read = 0;
    // SAFETY: our own process and a buffer of ours of that size; an unreadable address makes
    // the call fail.
    let ok = unsafe {
        ReadProcessMemory(GetCurrentProcess(), address as *const c_void, out.as_mut_ptr().cast(), out.len(), &mut read)
    };
    ok != 0 && read == out.len()
}

pub fn u8(address: usize) -> Option<u8> {
    let mut b = [0; 1];
    bytes(address, &mut b).then(|| b[0])
}

pub fn u32(address: usize) -> Option<u32> {
    let mut b = [0; 4];
    bytes(address, &mut b).then(|| u32::from_le_bytes(b))
}

#[cfg(not(windows))]
pub fn bytes(address: usize, out: &mut [u8]) -> bool {
    #[cfg(test)]
    if crate::pengvin::host().is_none() {
        return crate::pengvin::tests::own_read(address, out);
    }
    address >= 0x1_0000 && crate::pengvin::host().is_some_and(|h| h.read(address, out))
}

#[cfg(not(windows))]
fn write(address: usize, bytes: &[u8]) -> bool {
    #[cfg(test)]
    if crate::pengvin::host().is_none() {
        return crate::pengvin::tests::own_write(address, bytes);
    }
    crate::pengvin::host().is_some_and(|h| h.write(address, bytes))
}

#[cfg(not(windows))]
pub fn write_u32(address: usize, value: u32) -> bool {
    write(address, &value.to_le_bytes())
}

#[cfg(not(windows))]
pub fn write_u64(address: usize, value: u64) -> bool {
    write(address, &value.to_le_bytes())
}

/// Writes `value` at `address` in our own process; false when the place cannot be written (a
/// write that fails instead of faulting).
#[cfg(windows)]
pub fn write_u32(address: usize, value: u32) -> bool {
    let mut done = 0usize;
    // SAFETY: a write within our own process, of four bytes of ours.
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory(GetCurrentProcess(), address as *const c_void, std::ptr::addr_of!(value).cast(), 4, &mut done) != 0
            && done == 4
    }
}

/// As `write_u32`, of eight bytes.
#[cfg(windows)]
pub fn write_u64(address: usize, value: u64) -> bool {
    let mut done = 0usize;
    // SAFETY: a write within our own process, of eight bytes of ours.
    unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::WriteProcessMemory(GetCurrentProcess(), address as *const c_void, std::ptr::addr_of!(value).cast(), 8, &mut done) != 0
            && done == 8
    }
}

pub fn u64(address: usize) -> Option<u64> {
    let mut b = [0; 8];
    bytes(address, &mut b).then(|| u64::from_le_bytes(b))
}
