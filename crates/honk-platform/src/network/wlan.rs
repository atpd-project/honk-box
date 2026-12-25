//! The connected Wi-Fi network from the Windows WLAN service.
//!
//! `wlanapi.dll` is loaded on first use: Windows Server lacks it without the Wireless LAN
//! feature, and a link-time import would keep honk from starting there.

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

use windows_sys::Win32::Foundation::{HANDLE, NO_ERROR};
use windows_sys::Win32::NetworkManagement::WiFi::{
    WLAN_CONNECTION_ATTRIBUTES, WLAN_INTERFACE_INFO, WLAN_INTERFACE_INFO_LIST, WLAN_INTF_OPCODE,
    WLAN_OPCODE_VALUE_TYPE, wlan_interface_state_connected, wlan_intf_opcode_current_connection,
};
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows_sys::core::GUID;

type Raw = unsafe extern "system" fn() -> isize;
type Open = unsafe extern "system" fn(u32, *const c_void, *mut u32, *mut HANDLE) -> u32;
type Close = unsafe extern "system" fn(HANDLE, *const c_void) -> u32;
type Enumerate =
    unsafe extern "system" fn(HANDLE, *const c_void, *mut *mut WLAN_INTERFACE_INFO_LIST) -> u32;
type Query = unsafe extern "system" fn(
    HANDLE,
    *const GUID,
    WLAN_INTF_OPCODE,
    *const c_void,
    *mut u32,
    *mut *mut c_void,
    *mut WLAN_OPCODE_VALUE_TYPE,
) -> u32;
type Free = unsafe extern "system" fn(*const c_void);

struct Wlan {
    open: Open,
    close: Close,
    enumerate: Enumerate,
    query: Query,
    free: Free,
}

fn load() -> Option<Wlan> {
    // SAFETY: the name is a NUL-terminated wide string; only System32 is searched. The library
    // stays loaded for the life of the process, so the functions below stay valid.
    let library = unsafe {
        LoadLibraryExW(
            windows_sys::w!("wlanapi.dll"),
            null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if library.is_null() {
        return None;
    }
    // SAFETY: each name is a NUL-terminated string, and each type is the signature that
    // `windows-sys` declares for the function of that name.
    unsafe {
        Some(Wlan {
            open: transmute::<Raw, Open>(GetProcAddress(
                library,
                windows_sys::s!("WlanOpenHandle"),
            )?),
            close: transmute::<Raw, Close>(GetProcAddress(
                library,
                windows_sys::s!("WlanCloseHandle"),
            )?),
            enumerate: transmute::<Raw, Enumerate>(GetProcAddress(
                library,
                windows_sys::s!("WlanEnumInterfaces"),
            )?),
            query: transmute::<Raw, Query>(GetProcAddress(
                library,
                windows_sys::s!("WlanQueryInterface"),
            )?),
            free: transmute::<Raw, Free>(GetProcAddress(
                library,
                windows_sys::s!("WlanFreeMemory"),
            )?),
        })
    }
}

pub(super) fn ssid() -> Option<String> {
    static WLAN: OnceLock<Option<Wlan>> = OnceLock::new();
    const CLIENT_VERSION: u32 = 2;

    let wlan = WLAN.get_or_init(load).as_ref()?;
    let mut negotiated = 0;
    let mut client = null_mut();
    // SAFETY: both out pointers are valid.
    if unsafe { (wlan.open)(CLIENT_VERSION, null(), &mut negotiated, &mut client) } != NO_ERROR {
        return None;
    }
    let ssid = wlan.connected_ssid(client);
    // SAFETY: `client` was opened above and is closed once.
    unsafe { (wlan.close)(client, null()) };
    ssid
}

impl Wlan {
    fn connected_ssid(&self, client: HANDLE) -> Option<String> {
        let mut list: *mut WLAN_INTERFACE_INFO_LIST = null_mut();
        // SAFETY: `list` receives a list the call allocates.
        if unsafe { (self.enumerate)(client, null(), &mut list) } != NO_ERROR || list.is_null() {
            return None;
        }
        // SAFETY: a successful call leaves `dwNumberOfItems` entries from `InterfaceInfo` on,
        // readable until `WlanFreeMemory`.
        let interfaces = unsafe {
            std::slice::from_raw_parts(
                (&raw const (*list).InterfaceInfo).cast::<WLAN_INTERFACE_INFO>(),
                (*list).dwNumberOfItems as usize,
            )
        };
        let ssid = interfaces
            .iter()
            .filter(|interface| interface.isState == wlan_interface_state_connected)
            .find_map(|interface| self.interface_ssid(client, &interface.InterfaceGuid));
        // SAFETY: the list came from `WlanEnumInterfaces` and `interfaces` is not read again.
        unsafe { (self.free)(list.cast()) };
        ssid
    }

    fn interface_ssid(&self, client: HANDLE, interface: &GUID) -> Option<String> {
        let mut size = 0;
        let mut data: *mut c_void = null_mut();
        // SAFETY: `interface` is a valid GUID, the out pointers are valid, and the value type is
        // optional.
        let code = unsafe {
            (self.query)(
                client,
                interface,
                wlan_intf_opcode_current_connection,
                null(),
                &mut size,
                &mut data,
                null_mut(),
            )
        };
        if code != NO_ERROR || data.is_null() {
            return None;
        }
        let ssid = (size as usize >= size_of::<WLAN_CONNECTION_ATTRIBUTES>()).then(|| {
            // SAFETY: this operation returns a `WLAN_CONNECTION_ATTRIBUTES`, whose size was
            // checked and which `WlanFreeMemory` below has not released yet.
            unsafe {
                (*data.cast::<WLAN_CONNECTION_ATTRIBUTES>())
                    .wlanAssociationAttributes
                    .dot11Ssid
            }
        });
        // SAFETY: `data` came from `WlanQueryInterface` and is not read again.
        unsafe { (self.free)(data) };
        let ssid = ssid?;
        ssid.ucSSID
            .get(..ssid.uSSIDLength as usize)
            .filter(|name| !name.is_empty())
            .map(|name| String::from_utf8_lossy(name).into_owned())
    }
}
