//! One handle of the driver.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::ptr::null;
use std::sync::Mutex;

use windows_sys::Win32::Foundation::{ERROR_IO_PENDING, GetLastError};
use windows_sys::Win32::System::IO::{DeviceIoControl, GetOverlappedResult, OVERLAPPED};
use windows_sys::Win32::System::Threading::CreateEventW;

use super::super::DriverFile;
use super::filter::Filter;
use super::install;
use crate::compat::sync::lock;

const fn control(access: u32, function: u32, method: u32) -> u32 {
    const NETWORK: u32 = 0x12;
    NETWORK << 16 | access << 14 | function << 2 | method
}

const READ: u32 = 1;
const READ_WRITE: u32 = 3;
const IN_DIRECT: u32 = 1;
const OUT_DIRECT: u32 = 2;
const INITIALIZE: u32 = control(READ_WRITE, 0x921, OUT_DIRECT);
const STARTUP: u32 = control(READ_WRITE, 0x922, IN_DIRECT);
const RECEIVE: u32 = control(READ, 0x923, OUT_DIRECT);
const SEND: u32 = control(READ_WRITE, 0x924, IN_DIRECT);

const MAGIC_DLL: u64 = 0x4C4C_4476_6964_5724;
const MAGIC_SYS: u64 = 0x5359_5376_6964_5723;
const VERSION: (u32, u32) = (2, 2);
/// Added to a priority of -30000..=30000.
const PRIORITY_BASE: u32 = 30_000;
const SEND_ONLY: u64 = 8;

const OUTBOUND: u32 = 1 << 17;
const IPV6: u32 = 1 << 20;
const CHECKSUMS: u32 = 1 << 21 | 1 << 22 | 1 << 23;

/// `WINDIVERT_ADDRESS`: where a packet was seen, or shall appear.
#[repr(C)]
#[derive(Clone, Default)]
pub(super) struct Address {
    timestamp: i64,
    flags: u32,
    reserved: u32,
    data: [u64; 8],
}

const _: () = assert!(size_of::<Address>() == 80);

impl Address {
    /// For a packet that leaves the host, by the route its own addresses give it.
    pub fn outbound(packet: &[u8]) -> Self {
        let v6 = packet.first().is_some_and(|first| first >> 4 == 6);
        Address {
            flags: OUTBOUND | CHECKSUMS | if v6 { IPV6 } else { 0 },
            ..Address::default()
        }
    }

    pub fn checksums_ok(&self) -> bool {
        self.flags & CHECKSUMS == CHECKSUMS
    }
}

pub(super) struct Device {
    handle: OwnedHandle,
    /// Signalled when a request ends, so whoever makes one holds this until then.
    done: Mutex<OwnedHandle>,
}

impl AsRawHandle for Device {
    fn as_raw_handle(&self) -> RawHandle {
        self.handle.as_raw_handle()
    }
}

fn halves(low: u64, high: u64) -> [u8; 16] {
    (u128::from(low) | u128::from(high) << 64).to_le_bytes()
}

impl Device {
    pub fn open(filter: &Filter, find: fn() -> io::Result<DriverFile>) -> io::Result<Self> {
        let handle = install::open_or_install(find)?;
        // SAFETY: no name and no attributes are passed.
        let done = unsafe { CreateEventW(null(), 1, 0, null()) };
        if done.is_null() {
            return Err(io::Error::last_os_error());
        }
        let device = Device {
            handle,
            // SAFETY: the call above made the event, and nothing else owns it.
            done: Mutex::new(unsafe { OwnedHandle::from_raw_handle(done) }),
        };

        let mut version = [0u8; 64];
        let head = halves(MAGIC_DLL, u64::from(VERSION.0) | u64::from(VERSION.1) << 32);
        if let Some(start) = version.get_mut(..16) {
            start.copy_from_slice(&head);
        }
        if let Some(bits) = version.get_mut(16) {
            *bits = 64;
        }
        let flags = if filter.send_only { SEND_ONLY } else { 0 };
        // The sending handle comes first in line, the others at the normal place.
        let priority = PRIORITY_BASE * if filter.send_only { 2 } else { 1 };
        // Layer 0 is the network layer.
        let request = halves(u64::from(priority) << 32, flags);
        // SAFETY: `version` is writable for its whole length.
        unsafe {
            device.request(INITIALIZE, request, version.as_mut_ptr(), version.len())?;
        }
        let magic = version
            .first_chunk()
            .map(|bytes| u64::from_le_bytes(*bytes));
        let major = version.get(8).copied().unwrap_or(0);
        if magic != Some(MAGIC_SYS) || u32::from(major) != VERSION.0 {
            return Err(io::Error::other(
                "another version of the WinDivert driver is loaded",
            ));
        }
        let program = filter.program.as_ptr().cast_mut();
        // SAFETY: the driver only reads this request's buffer.
        unsafe {
            device.request(
                STARTUP,
                halves(filter.flags, 0),
                program,
                filter.program.len(),
            )?;
        }
        Ok(device)
    }

    /// Makes one request, after any other, and waits for its end.
    ///
    /// # Safety
    ///
    /// `buffer` must be valid for `len` bytes, and writable unless `code` only reads it. The same
    /// holds for what `input` points to.
    unsafe fn request(
        &self,
        code: u32,
        input: [u8; 16],
        buffer: *mut u8,
        len: usize,
    ) -> io::Result<usize> {
        let event = lock(&self.done);
        let mut overlapped = OVERLAPPED {
            hEvent: event.as_raw_handle(),
            ..OVERLAPPED::default()
        };
        let handle = self.handle.as_raw_handle();
        let len = u32::try_from(len).map_err(io::Error::other)?;
        let mut returned = 0;
        // SAFETY: the caller answers for `buffer`; it and the locals outlive the request, whose
        // end is awaited below.
        let done = unsafe {
            DeviceIoControl(
                handle,
                code,
                input.as_ptr().cast(),
                input.len() as u32,
                buffer.cast(),
                len,
                &mut returned,
                &mut overlapped,
            )
        };
        if done == 0 {
            // SAFETY: no pointers are passed.
            let error = unsafe { GetLastError() };
            if error != ERROR_IO_PENDING {
                return Err(io::Error::from_raw_os_error(error as i32));
            }
            // SAFETY: `overlapped` belongs to the request just made.
            if unsafe { GetOverlappedResult(handle, &overlapped, &mut returned, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(returned as usize)
    }

    /// Waits for packets, which it puts back to back, and returns their bytes and number.
    pub fn receive(
        &self,
        packets: &mut [u8],
        addresses: &mut [Address],
    ) -> io::Result<(usize, usize)> {
        let mut size = size_of_val(addresses) as u32;
        let input = halves(addresses.as_mut_ptr() as u64, (&raw mut size) as u64);
        // SAFETY: `packets`, `addresses` and `size`, their length in bytes, are writable until
        // this returns.
        let len = unsafe { self.request(RECEIVE, input, packets.as_mut_ptr(), packets.len())? };
        Ok((len, size as usize / size_of::<Address>()))
    }

    /// Sends packets that lie back to back, one for each address.
    pub fn send(&self, packets: &[u8], addresses: &[Address]) -> io::Result<()> {
        let input = halves(addresses.as_ptr() as u64, size_of_val(addresses) as u64);
        let buffer = packets.as_ptr().cast_mut();
        // SAFETY: the driver only reads this request's buffer and addresses.
        unsafe { self.request(SEND, input, buffer, packets.len())? };
        Ok(())
    }
}
