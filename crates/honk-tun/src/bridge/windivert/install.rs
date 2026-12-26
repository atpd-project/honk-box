//! Loading the driver. Like the WinDivert DLL this creates a service, starts it and marks it for
//! deletion, so that nothing is left once Windows restarts.

use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_NO_SUCH_DEVICE, ERROR_OBJECT_ALREADY_EXISTS,
    ERROR_PATH_NOT_FOUND, ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_DISABLED,
    ERROR_SERVICE_EXISTS, ERROR_SERVICE_MARKED_FOR_DELETE, GENERIC_READ, GENERIC_WRITE,
    INVALID_HANDLE_VALUE, WAIT_ABANDONED, WAIT_OBJECT_0,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED, OPEN_EXISTING,
};
use windows_sys::Win32::System::Services::{
    ChangeServiceConfigW, CloseServiceHandle, CreateServiceW, DeleteService, OpenSCManagerW,
    OpenServiceW, SC_HANDLE, SC_MANAGER_ALL_ACCESS, SERVICE_ALL_ACCESS, SERVICE_DEMAND_START,
    SERVICE_ERROR_NORMAL, SERVICE_KERNEL_DRIVER, SERVICE_NO_CHANGE, StartServiceW,
};
use windows_sys::Win32::System::Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject};
use windows_sys::core::w;

use super::super::DriverFile;

const LOCK_TIMEOUT_MS: u32 = 90_000;
const READY_TIMEOUT: Duration = Duration::from_secs(60);
const READY_INTERVAL: Duration = Duration::from_millis(50);

fn is(error: &io::Error, codes: &[u32]) -> bool {
    error
        .raw_os_error()
        .is_some_and(|code| codes.contains(&(code as u32)))
}

fn context(what: &str, error: &io::Error) -> io::Error {
    let hint = if is(error, &[ERROR_ACCESS_DENIED]) {
        "; honk must run as administrator"
    } else {
        ""
    };
    io::Error::new(error.kind(), format!("{what}: {error}{hint}"))
}

/// `None` while the driver is not loaded.
fn open() -> io::Result<Option<OwnedHandle>> {
    // SAFETY: the name is a wide string that ends in a zero.
    let handle = unsafe {
        CreateFileW(
            w!(r"\\.\WinDivert"),
            GENERIC_READ | GENERIC_WRITE,
            0,
            null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED,
            null_mut(),
        )
    };
    if handle != INVALID_HANDLE_VALUE {
        // SAFETY: the call above opened the handle, and nothing else owns it.
        return Ok(Some(unsafe { OwnedHandle::from_raw_handle(handle) }));
    }
    let error = io::Error::last_os_error();
    let absent = [
        ERROR_FILE_NOT_FOUND,
        ERROR_PATH_NOT_FOUND,
        ERROR_NO_SUCH_DEVICE,
    ];
    if is(&error, &absent) {
        return Ok(None);
    }
    Err(context("cannot open the WinDivert driver", &error))
}

pub(super) fn open_or_install(find: fn() -> io::Result<DriverFile>) -> io::Result<OwnedHandle> {
    if let Some(device) = open()? {
        return Ok(device);
    }
    let _lock = InstallLock::take()?;
    if let Some(device) = open()? {
        return Ok(device);
    }
    // Kept open until the driver runs, so nothing can change the file after its check.
    let (path, _file) = find()?;
    let manager = Service::manager()?;
    let deadline = Instant::now() + READY_TIMEOUT;
    loop {
        let started = manager.start_driver(&path);
        // Another program that uses WinDivert may be installing or removing it right now.
        let passing = [
            ERROR_SERVICE_MARKED_FOR_DELETE,
            ERROR_SERVICE_DISABLED,
            ERROR_OBJECT_ALREADY_EXISTS,
        ];
        let failed = match started {
            Err(error) if !is(&error, &passing) => {
                return Err(context("cannot load the WinDivert driver", &error));
            }
            started => started.err(),
        };
        if let Some(device) = open()? {
            return Ok(device);
        }
        if Instant::now() >= deadline {
            let error = failed.unwrap_or_else(|| io::ErrorKind::TimedOut.into());
            return Err(context("the WinDivert driver did not start", &error));
        }
        std::thread::sleep(READY_INTERVAL);
    }
}

/// Held by every program that installs WinDivert while it does so.
struct InstallLock(OwnedHandle);

impl InstallLock {
    fn take() -> io::Result<Self> {
        // SAFETY: the name is a wide string that ends in a zero.
        let mutex = unsafe { CreateMutexW(null(), 0, w!("WinDivertDriverInstallMutex")) };
        if mutex.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the call above opened the mutex, and nothing else owns the handle.
        let mutex = unsafe { OwnedHandle::from_raw_handle(mutex) };
        // SAFETY: `mutex` is open.
        match unsafe { WaitForSingleObject(mutex.as_raw_handle(), LOCK_TIMEOUT_MS) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(InstallLock(mutex)),
            _ => Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "another program keeps installing the WinDivert driver",
            )),
        }
    }
}

impl Drop for InstallLock {
    fn drop(&mut self) {
        // SAFETY: this thread took the mutex: the lock never leaves `open_or_install`.
        unsafe { ReleaseMutex(self.0.as_raw_handle()) };
    }
}

struct Service(SC_HANDLE);

impl Drop for Service {
    fn drop(&mut self) {
        // SAFETY: the handle is open and closed only here.
        unsafe { CloseServiceHandle(self.0) };
    }
}

impl Service {
    fn check(handle: SC_HANDLE) -> io::Result<Self> {
        if handle.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Service(handle))
        }
    }

    fn manager() -> io::Result<Self> {
        // SAFETY: null names mean this computer and its active database.
        Self::check(unsafe { OpenSCManagerW(null(), null(), SC_MANAGER_ALL_ACCESS) })
            .map_err(|error| context("cannot load the WinDivert driver", &error))
    }

    fn existing(&self) -> io::Result<Self> {
        // SAFETY: the manager is open, and the name ends in a zero.
        Self::check(unsafe { OpenServiceW(self.0, w!("WinDivert"), SERVICE_ALL_ACCESS) })
    }

    fn driver(&self, path: &[u16]) -> io::Result<Self> {
        if let Ok(service) = self.existing() {
            // SAFETY: the service is open, `path` ends in a zero, and null leaves a setting.
            let changed = unsafe {
                ChangeServiceConfigW(
                    service.0,
                    SERVICE_NO_CHANGE,
                    SERVICE_NO_CHANGE,
                    SERVICE_NO_CHANGE,
                    path.as_ptr(),
                    null(),
                    null_mut(),
                    null(),
                    null(),
                    null(),
                    null(),
                )
            };
            return if changed == 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(service)
            };
        }
        // SAFETY: the manager is open, and every string ends in a zero.
        let created = Self::check(unsafe {
            CreateServiceW(
                self.0,
                w!("WinDivert"),
                w!("WinDivert"),
                SERVICE_ALL_ACCESS,
                SERVICE_KERNEL_DRIVER,
                SERVICE_DEMAND_START,
                SERVICE_ERROR_NORMAL,
                path.as_ptr(),
                null(),
                null_mut(),
                null(),
                null(),
                null(),
            )
        });
        match created {
            Err(error) if is(&error, &[ERROR_SERVICE_EXISTS]) => self.existing(),
            created => created,
        }
    }

    fn start_driver(&self, path: &Path) -> io::Result<()> {
        let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let service = self.driver(&path)?;
        // SAFETY: the service is open, and gets no arguments.
        if unsafe { StartServiceW(service.0, 0, null()) } != 0 {
            // SAFETY: the service is open. It lasts as long as the driver runs.
            unsafe { DeleteService(service.0) };
            return Ok(());
        }
        let error = io::Error::last_os_error();
        if is(&error, &[ERROR_SERVICE_ALREADY_RUNNING]) {
            return Ok(());
        }
        Err(error)
    }
}
