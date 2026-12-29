//! The bridge's own TUN.

use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;

/// Android keeps the node in `/dev`.
const NODES: [&str; 2] = ["/dev/net/tun", "/dev/tun"];

/// Creates the interface `name`, which goes when the file is closed. Fails when there already is
/// one of that name.
pub fn create(name: &str) -> io::Result<File> {
    let open = |node: &&str| {
        File::options()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(node)
    };
    let [first, second] = &NODES;
    let file = match open(first) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => open(second)?,
        opened => opened?,
    };

    #[allow(unsafe_code, reason = "a C struct for which zeros are valid")]
    // SAFETY: `ifreq` holds only integers, byte arrays and pointers.
    let mut request: libc::ifreq = unsafe { std::mem::zeroed() };
    // One byte stays zero to end the name.
    let room = request.ifr_name.len() - 1;
    if name.is_empty() || name.len() > room {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    for (to, from) in request.ifr_name.iter_mut().zip(name.bytes()) {
        *to = from as libc::c_char;
    }
    let flags = libc::IFF_TUN | libc::IFF_NO_PI | libc::IFF_VNET_HDR | libc::IFF_TUN_EXCL;
    request.ifr_ifru.ifru_flags = flags as libc::c_short;
    #[allow(unsafe_code, reason = "TUNSETIFF has no safe wrapper")]
    // SAFETY: `file` is an open TUN descriptor and `request` lives through the call.
    let set = unsafe { libc::ioctl(file.as_raw_fd(), libc::TUNSETIFF, &raw mut request) };
    if set < 0 {
        return Err(io::Error::last_os_error());
    }
    // Without merged UDP, which a client's TUN may refuse.
    crate::device::restrict_to_tcp(file.as_raw_fd())?;
    Ok(file)
}
