use std::ffi::OsString;
use std::io::{self, Read as _, Seek as _, Write as _};
use std::os::windows::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, ERROR_FILE_NOT_FOUND,
    ERROR_LOCK_VIOLATION, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS, FALSE, GENERIC_ALL, GENERIC_READ,
    GENERIC_WRITE, GetLastError, HANDLE, HLOCAL, INVALID_HANDLE_VALUE, LocalFree, TRUE,
};
use windows_sys::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GetSecurityInfo, NO_MULTIPLE_TRUSTEE, SE_FILE_OBJECT, SET_ACCESS,
    SetEntriesInAclW, SetSecurityInfo, TRUSTEE_IS_SID, TRUSTEE_IS_USER,
    TRUSTEE_IS_WELL_KNOWN_GROUP, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
    CONTAINER_INHERIT_ACE, CreateWellKnownSid, DACL_SECURITY_INFORMATION, EqualSid, GetAce,
    GetAclInformation, GetLengthSid, GetSecurityDescriptorControl, GetSecurityDescriptorDacl,
    GetSecurityDescriptorOwner, GetTokenInformation, INHERITED_ACE, InitializeSecurityDescriptor,
    IsValidSid, NO_INHERITANCE, OBJECT_INHERIT_ACE, OWNER_SECURITY_INFORMATION,
    PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID, SE_DACL_PROTECTED,
    SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR, SECURITY_MAX_SID_SIZE, SetSecurityDescriptorControl,
    SetSecurityDescriptorDacl, TOKEN_QUERY, TOKEN_USER, TokenUser, WinBuiltinAdministratorsSid,
    WinLocalSystemSid,
};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CREATE_NEW, CreateDirectoryW, CreateFileW, DeleteFileW,
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FlushFileBuffers,
    GetFileInformationByHandle, GetFinalPathNameByHandleW, LOCKFILE_EXCLUSIVE_LOCK,
    LOCKFILE_FAIL_IMMEDIATELY, LockFileEx, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
    MoveFileExW, OPEN_EXISTING, READ_CONTROL, REPLACEFILE_IGNORE_MERGE_ERRORS, ReplaceFileW,
    UnlockFileEx, VOLUME_NAME_DOS, WRITE_DAC,
};
use windows_sys::Win32::System::IO::OVERLAPPED;
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

use super::{FileIdentity, LockMode, RefusalRule, SecureFsError};

/// Permanent Win32 ABI constants (`Win32::System::SystemServices` is intentionally
/// not pulled in as an extra `windows-sys` feature).
const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
const SECURITY_DESCRIPTOR_REVISION: u32 = 1;

/// High-offset sentinel byte locked via `LockFileEx`, leaving offset `0..64`
/// readable so another process can inspect the holder's PID despite Windows
/// mandatory byte-range locking.
const SENTINEL_LOCK_OFFSET_HIGH: u32 = 0xFFFF_FFFF;
const SENTINEL_LOCK_OFFSET_LOW: u32 = 0x0000_0000;
const DIR_LOCK_FILE: &str = ".honk.lock";
const USERSPACE_LOCK_FILE: &str = "honk-userspace.lock";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug)]
struct OwnedHandle(HANDLE);

// SAFETY: Win32 file handles are kernel objects safe to send and share across threads.
unsafe impl Send for OwnedHandle {}
unsafe impl Sync for OwnedHandle {}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
            // SAFETY: `OwnedHandle` exclusively owns this live handle.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

struct LocalAllocGuard(*mut core::ffi::c_void);

impl Drop for LocalAllocGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: pointer was allocated by Win32 `LocalAlloc`-backed APIs.
            unsafe {
                LocalFree(self.0 as HLOCAL);
            }
        }
    }
}

struct AllowedSids {
    sids: Vec<(Vec<u32>, i32)>,
}

impl AllowedSids {
    fn current() -> Result<Self, SecureFsError> {
        let mut sids: Vec<(Vec<u32>, i32)> = Vec::with_capacity(3);
        let user = current_process_user_sid()?;
        sids.push((user, TRUSTEE_IS_USER));
        for well_known in [WinLocalSystemSid, WinBuiltinAdministratorsSid] {
            let sid = well_known_sid(well_known)?;
            if !sids.iter().any(|(existing, _)| sids_equal(existing, &sid)) {
                sids.push((sid, TRUSTEE_IS_WELL_KNOWN_GROUP));
            }
        }
        Ok(Self { sids })
    }

    fn contains(&self, candidate: PSID) -> bool {
        self.sids.iter().any(|(allowed, _)| {
            // SAFETY: both pointers are valid SIDs for the duration of this call;
            // `allowed` is 4-byte aligned (`Vec<u32>`).
            unsafe {
                EqualSid(
                    allowed.as_ptr().cast::<core::ffi::c_void>().cast_mut(),
                    candidate,
                ) != FALSE
            }
        })
    }

    fn build_dacl(&mut self, inherit_for_dir: bool) -> Result<LocalAllocGuard, SecureFsError> {
        let inheritance = if inherit_for_dir {
            OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE
        } else {
            NO_INHERITANCE
        };
        let mut entries = Vec::with_capacity(self.sids.len());
        for (sid, trustee_type) in &mut self.sids {
            entries.push(EXPLICIT_ACCESS_W {
                grfAccessPermissions: GENERIC_ALL,
                grfAccessMode: SET_ACCESS,
                grfInheritance: inheritance,
                Trustee: TRUSTEE_W {
                    pMultipleTrustee: null_mut(),
                    MultipleTrusteeOperation: NO_MULTIPLE_TRUSTEE,
                    TrusteeForm: TRUSTEE_IS_SID,
                    TrusteeType: *trustee_type,
                    ptstrName: sid.as_mut_ptr().cast::<u16>(),
                },
            });
        }
        let mut acl: *mut ACL = null_mut();
        // SAFETY: `entries` outlives the call; `acl` is freed via `LocalAllocGuard`.
        let status =
            unsafe { SetEntriesInAclW(entries.len() as u32, entries.as_ptr(), null(), &mut acl) };
        if status != ERROR_SUCCESS || acl.is_null() {
            return Err(SecureFsError::Io(io::ErrorKind::PermissionDenied));
        }
        Ok(LocalAllocGuard(acl.cast()))
    }
}

struct PrivateSecurity {
    _acl: LocalAllocGuard,
    sd: Box<SECURITY_DESCRIPTOR>,
}

impl PrivateSecurity {
    fn new(inherit_for_dir: bool) -> Result<Self, SecureFsError> {
        let mut allowed = AllowedSids::current()?;
        let acl = allowed.build_dacl(inherit_for_dir)?;
        // SAFETY: `SECURITY_DESCRIPTOR` is a plain C struct safe to zero-initialize.
        let mut sd = Box::new(unsafe { std::mem::zeroed::<SECURITY_DESCRIPTOR>() });
        let sd_ptr = (&mut *sd as *mut SECURITY_DESCRIPTOR) as PSECURITY_DESCRIPTOR;
        // SAFETY: `sd` is pinned on the heap and outlives `SECURITY_ATTRIBUTES`.
        if unsafe { InitializeSecurityDescriptor(sd_ptr, SECURITY_DESCRIPTOR_REVISION) } == FALSE {
            return Err(last_err());
        }
        if unsafe { SetSecurityDescriptorDacl(sd_ptr, TRUE, acl.0 as *const ACL, FALSE) } == FALSE {
            return Err(last_err());
        }
        if unsafe { SetSecurityDescriptorControl(sd_ptr, SE_DACL_PROTECTED, SE_DACL_PROTECTED) }
            == FALSE
        {
            return Err(last_err());
        }
        Ok(Self { _acl: acl, sd })
    }

    fn attrs(&mut self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: (&mut *self.sd as *mut SECURITY_DESCRIPTOR).cast(),
            bInheritHandle: FALSE,
        }
    }
}

#[derive(Debug)]
pub(super) struct SecureDir {
    path: PathBuf,
    create_lock: bool,
    tighten: bool,
    _handle: OwnedHandle,
}

impl SecureDir {
    pub(super) fn open_child(
        parent: &Path,
        name: &str,
        create: bool,
        tighten: bool,
    ) -> Result<Self, SecureFsError> {
        let child = parent.join(name);
        let child_w = to_wide(&child);
        if create {
            let mut security = PrivateSecurity::new(true)?;
            let attrs = security.attrs();
            // SAFETY: `child_w` is NUL-terminated and `attrs` references live `security`.
            let created = unsafe { CreateDirectoryW(child_w.as_ptr(), &attrs) };
            if created == FALSE {
                // SAFETY: reads thread-local last Win32 error.
                let code = unsafe { GetLastError() };
                if code != ERROR_ALREADY_EXISTS {
                    return Err(map_win32_err(code));
                }
            }
        }
        // Reject reparse points and non-directories before requesting `WRITE_DAC`.
        let _probe = ensure_dir_not_reparse(&child)?;
        let access = READ_CONTROL | FILE_READ_ATTRIBUTES | if tighten { WRITE_DAC } else { 0 };
        let handle = open_handle_nofollow(
            &child,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )?;
        let info = query_handle_info(&handle)?;
        ensure_not_reparse(&info)?;
        if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
            return Err(SecureFsError::Unsafe(RefusalRule::NotDirectory));
        }
        check_or_tighten_dacl(&handle, true, tighten)?;
        let resolved = final_path_from_handle(&handle).unwrap_or(child);
        Ok(Self {
            path: resolved,
            create_lock: create,
            tighten,
            _handle: handle,
        })
    }

    pub(super) fn open_existing(path: &Path) -> Result<Self, SecureFsError> {
        let handle = ensure_dir_not_reparse(path)?;
        let resolved = final_path_from_handle(&handle).unwrap_or_else(|_| path.to_path_buf());
        Ok(Self {
            path: resolved,
            create_lock: false,
            tighten: false,
            _handle: handle,
        })
    }

    pub(super) fn resolved_path(&self) -> Result<PathBuf, SecureFsError> {
        Ok(self.path.clone())
    }

    pub(super) fn sync(&self) -> Result<(), SecureFsError> {
        // NTFS journals directory metadata; `FlushFileBuffers` rejects directory handles.
        Ok(())
    }

    pub(super) fn entry_exists(&self, name: &str) -> Result<bool, SecureFsError> {
        let path = self.path.join(name);
        match open_handle_nofollow(
            &path,
            FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        ) {
            Ok(_) => Ok(true),
            Err(SecureFsError::NotFound) => Ok(false),
            Err(error) => Err(error),
        }
    }

    pub(super) fn inspect_file(
        &self,
        name: &str,
        tighten: bool,
    ) -> Result<FileIdentity, SecureFsError> {
        let path = self.path.join(name);
        // Reject reparse points and directories before requesting `WRITE_DAC`.
        if !probe_existing_regular_file(&path)? {
            return Err(SecureFsError::NotFound);
        }
        let access = READ_CONTROL | FILE_READ_ATTRIBUTES | if tighten { WRITE_DAC } else { 0 };
        let handle = open_handle_nofollow(
            &path,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            None,
        )?;
        let info = query_handle_info(&handle)?;
        ensure_not_reparse(&info)?;
        if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            return Err(SecureFsError::Unsafe(RefusalRule::NotFile));
        }
        check_or_tighten_dacl(&handle, false, tighten)?;
        Ok(identity_from_info(&info))
    }

    pub(super) fn create_or_inspect_file(
        &self,
        name: &str,
        tighten: bool,
    ) -> Result<(FileIdentity, bool), SecureFsError> {
        let path = self.path.join(name);
        let mut security = PrivateSecurity::new(false)?;
        let attrs = security.attrs();
        match open_handle_nofollow(
            &path,
            GENERIC_READ | GENERIC_WRITE | READ_CONTROL | WRITE_DAC,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
            Some(&attrs),
        ) {
            Ok(handle) => {
                let info = query_handle_info(&handle)?;
                ensure_not_reparse(&info)?;
                check_or_tighten_dacl(&handle, false, tighten)?;
                Ok((identity_from_info(&info), true))
            }
            Err(SecureFsError::AlreadyExists) => {
                self.inspect_file(name, tighten).map(|id| (id, false))
            }
            Err(error) => Err(error),
        }
    }

    pub(super) fn try_lock(&self, mode: LockMode) -> Result<FileLock, SecureFsError> {
        let lock_path = self.path.join(DIR_LOCK_FILE);
        open_and_lock(&lock_path, mode, self.create_lock, self.tighten)
    }

    pub(super) fn rename_noreplace(&self, from: &str, to: &str) -> Result<(), SecureFsError> {
        let from_w = to_wide(&self.path.join(from));
        let to_w = to_wide(&self.path.join(to));
        // SAFETY: both paths are NUL-terminated; flags=0 refuses replacing an existing target.
        if unsafe { MoveFileExW(from_w.as_ptr(), to_w.as_ptr(), 0) } == FALSE {
            return Err(last_err());
        }
        Ok(())
    }

    pub(super) fn remove_file(&self, name: &str) -> Result<(), SecureFsError> {
        let target_w = to_wide(&self.path.join(name));
        // SAFETY: `target_w` is NUL-terminated.
        if unsafe { DeleteFileW(target_w.as_ptr()) } == FALSE {
            // SAFETY: reads thread-local last Win32 error.
            let code = unsafe { GetLastError() };
            if code != ERROR_FILE_NOT_FOUND && code != ERROR_PATH_NOT_FOUND {
                return Err(map_win32_err(code));
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(super) struct FileLock {
    handle: Option<OwnedHandle>,
}

impl FileLock {
    pub(super) fn write_pid(&mut self, pid: u32) -> io::Result<()> {
        let Some(handle) = self.handle.as_ref() else {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "cannot write PID to absent read-only lock",
            ));
        };
        let mut file = borrow_for_io(handle.0)?;
        file.set_len(0)?;
        file.rewind()?;
        writeln!(file, "{pid}")?;
        // SAFETY: flushes the underlying Win32 handle without closing it via `ManuallyDrop`.
        unsafe {
            let _ = FlushFileBuffers(handle.0);
        }
        Ok(())
    }
}

impl Drop for FileLock {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.as_ref() {
            let mut overlapped = sentinel_overlapped();
            // SAFETY: unlocks the sentinel range acquired by `open_and_lock` before handle closes.
            unsafe {
                let _ = UnlockFileEx(handle.0, 0, 1, 0, &mut overlapped);
            }
        }
    }
}

fn open_and_lock(
    path: &Path,
    mode: LockMode,
    create: bool,
    tighten: bool,
) -> Result<FileLock, SecureFsError> {
    let read_only = matches!(mode, LockMode::Shared) && !tighten;
    let may_create = create || matches!(mode, LockMode::Exclusive);

    let exists = probe_existing_regular_file(path)?;
    let handle = if !exists {
        if !may_create {
            // Read-only shared lock on a directory with no lock file yet leaves it untouched.
            return Ok(FileLock { handle: None });
        }
        let mut security = PrivateSecurity::new(false)?;
        let attrs = security.attrs();
        let access = if read_only {
            GENERIC_READ | READ_CONTROL | FILE_READ_ATTRIBUTES
        } else {
            GENERIC_READ | GENERIC_WRITE | READ_CONTROL | if tighten { WRITE_DAC } else { 0 }
        };
        // Explicitly omit `FILE_SHARE_DELETE` so locked files cannot be unlinked or renamed.
        match open_handle_nofollow(
            path,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
            Some(&attrs),
        ) {
            Ok(handle) => handle,
            Err(SecureFsError::AlreadyExists) => {
                // Re-probe before reopening so a racing symlink/reparse point reports `Symlink`.
                if !probe_existing_regular_file(path)? {
                    return Err(SecureFsError::NotFound);
                }
                open_existing_lock_handle(path, read_only, tighten)?
            }
            Err(error) => return Err(error),
        }
    } else {
        open_existing_lock_handle(path, read_only, tighten)?
    };

    let info = query_handle_info(&handle)?;
    ensure_not_reparse(&info)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        return Err(SecureFsError::Unsafe(RefusalRule::NotFile));
    }
    check_or_tighten_dacl(&handle, false, tighten)?;
    let flags = LOCKFILE_FAIL_IMMEDIATELY
        | match mode {
            LockMode::Exclusive => LOCKFILE_EXCLUSIVE_LOCK,
            LockMode::Shared => 0,
        };
    let mut overlapped = sentinel_overlapped();
    // SAFETY: `handle` is live and `overlapped` outlives the synchronous `LockFileEx` call.
    if unsafe { LockFileEx(handle.0, flags, 0, 1, 0, &mut overlapped) } == FALSE {
        // SAFETY: reads thread-local last Win32 error.
        let code = unsafe { GetLastError() };
        return if code == ERROR_LOCK_VIOLATION {
            Err(SecureFsError::WouldBlock)
        } else {
            Err(map_win32_err(code))
        };
    }
    Ok(FileLock {
        handle: Some(handle),
    })
}

fn open_existing_lock_handle(
    path: &Path,
    read_only: bool,
    tighten: bool,
) -> Result<OwnedHandle, SecureFsError> {
    let access = if read_only {
        GENERIC_READ | READ_CONTROL | FILE_READ_ATTRIBUTES
    } else {
        GENERIC_READ | GENERIC_WRITE | READ_CONTROL | if tighten { WRITE_DAC } else { 0 }
    };
    // Explicitly omit `FILE_SHARE_DELETE` so locked files cannot be unlinked or renamed.
    open_handle_nofollow(
        path,
        access,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        None,
    )
}

pub(super) fn verify_path_identity(
    path: &Path,
    expected: FileIdentity,
) -> Result<(), SecureFsError> {
    let handle = open_handle_nofollow(
        path,
        FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        OPEN_EXISTING,
        FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
        None,
    )?;
    let info = query_handle_info(&handle)?;
    ensure_not_reparse(&info)?;
    if identity_from_info(&info) != expected {
        return Err(SecureFsError::Unsafe(RefusalRule::IdentityChanged));
    }
    Ok(())
}

pub(super) fn write_atomic(target: &Path, data: &[u8], replace: bool) -> Result<(), SecureFsError> {
    let parent = target.parent().ok_or(SecureFsError::NotFound)?;
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(SecureFsError::NotFound)?;
    let parent_handle = ensure_dir_not_reparse(parent)?;
    let resolved_parent = final_path_from_handle(&parent_handle).unwrap_or_else(|_| parent.into());
    let target = resolved_parent.join(name);
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let temp = resolved_parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut security = PrivateSecurity::new(false)?;
    let attrs = security.attrs();
    let handle = open_handle_nofollow(
        &temp,
        GENERIC_READ | GENERIC_WRITE | READ_CONTROL,
        0,
        CREATE_NEW,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        Some(&attrs),
    )?;
    let temp_w = to_wide(&temp);
    let target_w = to_wide(&target);
    let result = (|| -> Result<(), SecureFsError> {
        let mut file = borrow_for_io(handle.0)?;
        file.write_all(data)?;
        drop(file);
        // SAFETY: flushes buffered file data before replacement.
        if unsafe { FlushFileBuffers(handle.0) } == FALSE {
            return Err(last_err());
        }
        drop(handle);
        if replace {
            if probe_existing_regular_file(&target)? {
                match open_handle_nofollow(
                    &target,
                    READ_CONTROL | WRITE_DAC | FILE_READ_ATTRIBUTES,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
                    None,
                ) {
                    Ok(existing) => {
                        let existing_info = query_handle_info(&existing)?;
                        ensure_not_reparse(&existing_info)?;
                        if existing_info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                            return Err(SecureFsError::Unsafe(RefusalRule::NotFile));
                        }
                        // Tighten/verify existing target before ReplaceFileW so it can never
                        // copy an inherited or weak DACL onto the replacement file.
                        check_or_tighten_dacl(&existing, false, true)?;
                        drop(existing);
                    }
                    Err(SecureFsError::NotFound) => {}
                    Err(error) => return Err(error),
                }
            }
            // SAFETY: both paths are NUL-terminated; target DACL was verified/tightened above.
            let replaced = unsafe {
                ReplaceFileW(
                    target_w.as_ptr(),
                    temp_w.as_ptr(),
                    null(),
                    REPLACEFILE_IGNORE_MERGE_ERRORS,
                    null(),
                    null(),
                )
            };
            if replaced == FALSE {
                // SAFETY: reads thread-local last Win32 error.
                let code = unsafe { GetLastError() };
                if code == ERROR_FILE_NOT_FOUND {
                    // SAFETY: target does not exist yet; move temp into place durably.
                    if unsafe {
                        MoveFileExW(
                            temp_w.as_ptr(),
                            target_w.as_ptr(),
                            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
                        )
                    } == FALSE
                    {
                        return Err(last_err());
                    }
                } else {
                    return Err(map_win32_err(code));
                }
            }
        } else {
            // SAFETY: flags=0 fails if `target` already exists.
            if unsafe { MoveFileExW(temp_w.as_ptr(), target_w.as_ptr(), 0) } == FALSE {
                return Err(last_err());
            }
        }
        Ok(())
    })();
    if result.is_err() {
        // SAFETY: cleans up temp file on error before rename succeeded.
        unsafe {
            let _ = DeleteFileW(temp_w.as_ptr());
        }
    }
    result
}

pub(super) fn probe_writable_dir(dir: &Path) -> io::Result<()> {
    let dir_handle = ensure_dir_not_reparse(dir)
        .map_err(|error| io::Error::new(io::ErrorKind::PermissionDenied, error.to_string()))?;
    let resolved_dir = final_path_from_handle(&dir_handle).unwrap_or_else(|_| dir.to_path_buf());
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let probe = resolved_dir.join(format!(".honk-probe-{}-{seq}", std::process::id()));
    let mut security = PrivateSecurity::new(false).map_err(|_| {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "build probe file security descriptor",
        )
    })?;
    let attrs = security.attrs();
    let handle = open_handle_nofollow(
        &probe,
        GENERIC_WRITE,
        0,
        CREATE_NEW,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        Some(&attrs),
    )
    .map_err(|error| io::Error::new(io::ErrorKind::PermissionDenied, error.to_string()))?;
    let mut file = borrow_for_io(handle.0)?;
    let write_res = file.write_all(b"1");
    drop(file);
    drop(handle);
    let probe_w = to_wide(&probe);
    // SAFETY: removes probe file created exclusively above.
    unsafe {
        let _ = DeleteFileW(probe_w.as_ptr());
    }
    write_res
}

pub(super) fn acquire_data_dir_instance_lock(
    data_dir: &Path,
    wait: Duration,
) -> anyhow::Result<FileLock> {
    std::fs::create_dir_all(data_dir)?;
    let run_dir = SecureDir::open_child(data_dir, "run", true, true)
        .map_err(|error| anyhow::anyhow!("prepare runtime lock directory: {error}"))?;
    let lock_path = run_dir.resolved_path()?.join(USERSPACE_LOCK_FILE);
    let deadline = Instant::now() + wait;
    loop {
        match open_and_lock(&lock_path, LockMode::Exclusive, true, true) {
            Ok(mut lock) => {
                lock.write_pid(std::process::id())?;
                return Ok(lock);
            }
            Err(SecureFsError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(error @ SecureFsError::WouldBlock) => {
                return Err(anyhow::Error::new(error).context(format!(
                    "acquire instance lock {}: {error}",
                    lock_path.display()
                )));
            }
            Err(error) => {
                anyhow::bail!("acquire instance lock {}: {error}", lock_path.display());
            }
        }
    }
}

pub(super) fn read_lock_pid(path: &Path) -> io::Result<u32> {
    let handle = open_handle_nofollow(
        path,
        GENERIC_READ,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        OPEN_EXISTING,
        FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
        None,
    )
    .map_err(|error| io::Error::new(io::ErrorKind::PermissionDenied, error.to_string()))?;
    let info = query_handle_info(&handle)
        .map_err(|error| io::Error::new(io::ErrorKind::PermissionDenied, error.to_string()))?;
    ensure_not_reparse(&info)
        .map_err(|error| io::Error::new(io::ErrorKind::PermissionDenied, error.to_string()))?;
    let mut file = borrow_for_io(handle.0)?;
    file.rewind()?;
    let mut buf = [0u8; 64];
    let n = file.read(&mut buf)?;
    let text = std::str::from_utf8(&buf[..n])
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-UTF8 PID in lock file"))?;
    text.trim()
        .parse::<u32>()
        .ok()
        .filter(|&pid| pid > 0)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid PID in lock file"))
}

fn sentinel_overlapped() -> OVERLAPPED {
    let mut ov = OVERLAPPED::default();
    ov.Anonymous.Anonymous.Offset = SENTINEL_LOCK_OFFSET_LOW;
    ov.Anonymous.Anonymous.OffsetHigh = SENTINEL_LOCK_OFFSET_HIGH;
    ov
}

fn borrow_for_io(handle: HANDLE) -> io::Result<std::mem::ManuallyDrop<std::fs::File>> {
    use std::os::windows::io::FromRawHandle as _;

    // SAFETY: wrapped in `ManuallyDrop` so `OwnedHandle` remains sole closer.
    let file = unsafe { std::fs::File::from_raw_handle(handle) };
    Ok(std::mem::ManuallyDrop::new(file))
}

fn open_handle_nofollow(
    path: &Path,
    access: u32,
    share_mode: u32,
    disposition: u32,
    flags: u32,
    security: Option<&SECURITY_ATTRIBUTES>,
) -> Result<OwnedHandle, SecureFsError> {
    let wide = to_wide(path);
    let sa_ptr = security.map_or(null(), |sa| sa as *const SECURITY_ATTRIBUTES);
    // SAFETY: `wide` is NUL-terminated and `sa_ptr` is null or references live memory.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            access,
            share_mode,
            sa_ptr,
            disposition,
            flags,
            null_mut(),
        )
    };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(last_err());
    }
    Ok(OwnedHandle(handle))
}

fn ensure_dir_not_reparse(dir: &Path) -> Result<OwnedHandle, SecureFsError> {
    let handle = open_handle_nofollow(
        dir,
        FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        OPEN_EXISTING,
        FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
        None,
    )?;
    let info = query_handle_info(&handle)?;
    ensure_not_reparse(&info)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0 {
        return Err(SecureFsError::Unsafe(RefusalRule::NotDirectory));
    }
    Ok(handle)
}

fn probe_existing_regular_file(path: &Path) -> Result<bool, SecureFsError> {
    let handle = match open_handle_nofollow(
        path,
        FILE_READ_ATTRIBUTES,
        FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        OPEN_EXISTING,
        FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
        None,
    ) {
        Ok(handle) => handle,
        Err(SecureFsError::NotFound) => return Ok(false),
        Err(error) => return Err(error),
    };
    let info = query_handle_info(&handle)?;
    ensure_not_reparse(&info)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
        return Err(SecureFsError::Unsafe(RefusalRule::NotFile));
    }
    Ok(true)
}

fn query_handle_info(handle: &OwnedHandle) -> Result<BY_HANDLE_FILE_INFORMATION, SecureFsError> {
    // SAFETY: plain C struct safe to zero-initialize.
    let mut info = unsafe { std::mem::zeroed::<BY_HANDLE_FILE_INFORMATION>() };
    // SAFETY: `handle` is live and `info` is writable.
    if unsafe { GetFileInformationByHandle(handle.0, &mut info) } == FALSE {
        return Err(last_err());
    }
    Ok(info)
}

fn ensure_not_reparse(info: &BY_HANDLE_FILE_INFORMATION) -> Result<(), SecureFsError> {
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(SecureFsError::Unsafe(RefusalRule::Symlink));
    }
    Ok(())
}

fn identity_from_info(info: &BY_HANDLE_FILE_INFORMATION) -> FileIdentity {
    FileIdentity {
        volume: u64::from(info.dwVolumeSerialNumber),
        index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    }
}

fn final_path_from_handle(handle: &OwnedHandle) -> Result<PathBuf, SecureFsError> {
    // SAFETY: `handle` is live; passing length 0 queries required UTF-16 buffer length.
    let needed = unsafe { GetFinalPathNameByHandleW(handle.0, null_mut(), 0, VOLUME_NAME_DOS) };
    if needed == 0 {
        return Err(last_err());
    }
    let mut buf = vec![0u16; needed as usize];
    // SAFETY: `buf` holds `needed` writable UTF-16 code units.
    let written =
        unsafe { GetFinalPathNameByHandleW(handle.0, buf.as_mut_ptr(), needed, VOLUME_NAME_DOS) };
    if written == 0 || written as usize >= buf.len() {
        return Err(last_err());
    }
    let raw = OsString::from_wide(&buf[..written as usize]);
    let text = raw.to_string_lossy();
    let stripped = if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(local) = text.strip_prefix(r"\\?\") {
        local.to_owned()
    } else {
        return Ok(PathBuf::from(raw));
    };
    Ok(PathBuf::from(stripped))
}

fn check_or_tighten_dacl(
    handle: &OwnedHandle,
    is_dir: bool,
    tighten: bool,
) -> Result<(), SecureFsError> {
    let mut allowed = AllowedSids::current()?;
    match validate_handle_security(handle, &allowed) {
        Ok(()) => Ok(()),
        Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions)) if tighten => {
            let acl = allowed.build_dacl(is_dir)?;
            // SAFETY: `handle` was opened with `WRITE_DAC`; `acl` stays alive for the call.
            let status = unsafe {
                SetSecurityInfo(
                    handle.0,
                    SE_FILE_OBJECT,
                    DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                    null_mut(),
                    null_mut(),
                    acl.0 as *const ACL,
                    null(),
                )
            };
            if status != ERROR_SUCCESS {
                return Err(map_win32_err(status));
            }
            validate_handle_security(handle, &allowed)
        }
        Err(error) => Err(error),
    }
}

fn validate_handle_security(
    handle: &OwnedHandle,
    allowed: &AllowedSids,
) -> Result<(), SecureFsError> {
    let mut owner: PSID = null_mut();
    let mut dacl: *mut ACL = null_mut();
    let mut sd: PSECURITY_DESCRIPTOR = null_mut();
    // SAFETY: `handle` is live; `sd` is freed via `LocalAllocGuard`.
    let status = unsafe {
        GetSecurityInfo(
            handle.0,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            null_mut(),
            &mut dacl,
            null_mut(),
            &mut sd,
        )
    };
    if status != ERROR_SUCCESS || sd.is_null() {
        return Err(map_win32_err(status));
    }
    let _sd_guard = LocalAllocGuard(sd);

    let mut owner_sid: PSID = null_mut();
    let mut owner_defaulted = FALSE;
    // SAFETY: `sd` is a valid security descriptor owned by `_sd_guard`.
    if unsafe { GetSecurityDescriptorOwner(sd, &mut owner_sid, &mut owner_defaulted) } == FALSE
        || owner_sid.is_null()
        || unsafe { IsValidSid(owner_sid) } == FALSE
    {
        return Err(SecureFsError::Unsafe(RefusalRule::NotOwner));
    }
    if !allowed.contains(owner_sid) {
        return Err(SecureFsError::Unsafe(RefusalRule::NotOwner));
    }

    let mut control: u16 = 0;
    let mut revision: u32 = 0;
    // SAFETY: `sd` is valid.
    if unsafe { GetSecurityDescriptorControl(sd, &mut control, &mut revision) } == FALSE {
        return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
    }
    if control & SE_DACL_PROTECTED == 0 {
        return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
    }

    let mut dacl_present = FALSE;
    let mut dacl_defaulted = FALSE;
    // SAFETY: `sd` is valid.
    if unsafe { GetSecurityDescriptorDacl(sd, &mut dacl_present, &mut dacl, &mut dacl_defaulted) }
        == FALSE
        || dacl_present == FALSE
        || dacl.is_null()
    {
        return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
    }

    // SAFETY: plain C struct safe to zero-initialize.
    let mut size_info = unsafe { std::mem::zeroed::<ACL_SIZE_INFORMATION>() };
    // SAFETY: `dacl` points inside `sd` owned by `_sd_guard`.
    if unsafe {
        GetAclInformation(
            dacl,
            (&mut size_info as *mut ACL_SIZE_INFORMATION).cast(),
            size_of::<ACL_SIZE_INFORMATION>() as u32,
            AclSizeInformation,
        )
    } == FALSE
    {
        return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
    }

    let sid_offset = std::mem::offset_of!(ACCESS_ALLOWED_ACE, SidStart);
    let min_ace_size = sid_offset + 8;
    for index in 0..size_info.AceCount {
        let mut ace_ptr: *mut core::ffi::c_void = null_mut();
        // SAFETY: `index < size_info.AceCount`.
        if unsafe { GetAce(dacl, index, &mut ace_ptr) } == FALSE || ace_ptr.is_null() {
            return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
        }
        // SAFETY: `GetAce` returns a valid `ACE_HEADER` within `dacl`.
        let header = unsafe { &*(ace_ptr as *const ACE_HEADER) };
        if header.AceFlags & (INHERITED_ACE as u8) != 0 {
            return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
        }
        let ace_size = usize::from(header.AceSize);
        if header.AceType != ACCESS_ALLOWED_ACE_TYPE || ace_size < min_ace_size {
            return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
        }
        // SAFETY: `ace_size >= sid_offset + 8`, so byte `sid_offset + 1`
        // (`SID.SubAuthorityCount`) lies within the ACE allocation.
        let sub_auth_count = unsafe { ace_ptr.cast::<u8>().add(sid_offset + 1).read() };
        let required = sid_offset
            .checked_add(8)
            .and_then(|n| n.checked_add(4usize.checked_mul(usize::from(sub_auth_count))?));
        if required.is_none_or(|r| r > ace_size) {
            return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
        }
        // SAFETY: `AceType == ACCESS_ALLOWED_ACE_TYPE` and `ace_size` covers the full ACE + SID.
        let ace = unsafe { &*(ace_ptr as *const ACCESS_ALLOWED_ACE) };
        let sid = (&ace.SidStart as *const u32) as PSID;
        // SAFETY: checks SID validity before comparing with `allowed`.
        if unsafe { IsValidSid(sid) } == FALSE || !allowed.contains(sid) {
            return Err(SecureFsError::Unsafe(RefusalRule::WeakPermissions));
        }
    }
    Ok(())
}

fn current_process_user_sid() -> Result<Vec<u32>, SecureFsError> {
    let mut token_raw: HANDLE = null_mut();
    // SAFETY: `GetCurrentProcess` returns a pseudo-handle that must not be closed.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token_raw) } == FALSE {
        return Err(last_err());
    }
    let token = OwnedHandle(token_raw);
    let mut needed: u32 = 0;
    // SAFETY: probes required buffer size for `TokenUser`.
    unsafe {
        GetTokenInformation(token.0, TokenUser, null_mut(), 0, &mut needed);
    }
    if needed == 0 {
        return Err(last_err());
    }
    let mut buf = vec![0u64; (needed as usize).div_ceil(size_of::<u64>())];
    // SAFETY: `buf` is 8-byte aligned and holds at least `needed` writable bytes.
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            buf.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    } == FALSE
    {
        return Err(last_err());
    }
    // SAFETY: `buf` starts with a valid `TOKEN_USER` populated by `GetTokenInformation`.
    let user = unsafe { &*(buf.as_ptr() as *const TOKEN_USER) };
    copy_sid(user.User.Sid)
}

fn well_known_sid(kind: i32) -> Result<Vec<u32>, SecureFsError> {
    let mut buf = vec![0u32; (SECURITY_MAX_SID_SIZE as usize).div_ceil(size_of::<u32>())];
    let mut len = (buf.len() * size_of::<u32>()) as u32;
    // SAFETY: `buf` is 4-byte aligned and holds at least `SECURITY_MAX_SID_SIZE` writable bytes.
    if unsafe {
        CreateWellKnownSid(
            kind,
            null_mut(),
            buf.as_mut_ptr().cast::<core::ffi::c_void>(),
            &mut len,
        )
    } == FALSE
    {
        return Err(last_err());
    }
    buf.truncate((len as usize).div_ceil(size_of::<u32>()));
    Ok(buf)
}

fn copy_sid(sid: PSID) -> Result<Vec<u32>, SecureFsError> {
    // SAFETY: validates SID before reading its length and bytes.
    if sid.is_null() || unsafe { IsValidSid(sid) } == FALSE {
        return Err(SecureFsError::Unsafe(RefusalRule::NotOwner));
    }
    // SAFETY: `sid` passed `IsValidSid`.
    let len = unsafe { GetLengthSid(sid) } as usize;
    if len == 0 || len > SECURITY_MAX_SID_SIZE as usize {
        return Err(SecureFsError::Unsafe(RefusalRule::NotOwner));
    }
    let mut out = vec![0u32; len.div_ceil(size_of::<u32>())];
    // SAFETY: `sid` is valid for `len` bytes, `out` is 4-byte aligned and holds at least `len`
    // writable bytes, and does not overlap `sid`.
    unsafe {
        std::ptr::copy_nonoverlapping(sid.cast::<u8>(), out.as_mut_ptr().cast::<u8>(), len);
    }
    Ok(out)
}

fn sids_equal(left: &[u32], right: &[u32]) -> bool {
    // SAFETY: both slices hold valid, 4-byte-aligned SID bytes.
    unsafe {
        EqualSid(
            left.as_ptr().cast::<core::ffi::c_void>().cast_mut(),
            right.as_ptr().cast::<core::ffi::c_void>().cast_mut(),
        ) != FALSE
    }
}

fn to_wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn last_err() -> SecureFsError {
    // SAFETY: reads thread-local last Win32 error.
    map_win32_err(unsafe { GetLastError() })
}

fn map_win32_err(code: u32) -> SecureFsError {
    match code {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => SecureFsError::NotFound,
        ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS => SecureFsError::AlreadyExists,
        ERROR_LOCK_VIOLATION => SecureFsError::WouldBlock,
        other => SecureFsError::from(io::Error::from_raw_os_error(other as i32)),
    }
}
