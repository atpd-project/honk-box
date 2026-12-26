//! A [`Wire`] over the WinDivert 2.2 kernel driver, spoken to without its DLL as sing-box does.
//! The numbers here are those of `windivert_device.h` and `windivert.h`.

mod device;
mod filter;
mod install;

use std::io;
use std::ops::RangeInclusive;
use std::os::windows::io::{AsRawHandle, AsRawSocket, FromRawSocket, OwnedSocket, RawSocket};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use honk_netstack::wire::{IPV6_HEADER, L4Kind};
use windows_sys::Win32::Networking::WinSock::{
    AF_INET, INVALID_SOCKET, IPPROTO_TCP, IPPROTO_UDP, SIO_ACQUIRE_PORT_RESERVATION, SOCK_DGRAM,
    SOCK_STREAM, WSADATA, WSAGetLastError, WSAIoctl, WSAStartup, socket,
};
use windows_sys::Win32::System::IO::CancelIoEx;

use super::{BATCH_BYTES, BATCH_PACKETS, DriverFile, Replies, Wire};
use crate::compat::sync::lock;
use device::{Address, Device};
use filter::Filter;

const BLOCK_PORTS: u16 = 1024;
const MAX_BLOCKS: usize = 8;
const RETRY_DELAY: Duration = Duration::from_millis(100);
const MAX_RETRY_DELAY: Duration = Duration::from_secs(2);

pub(super) struct WinDivert {
    replies: Arc<Replies>,
    find: fn() -> io::Result<DriverFile>,
    out: Device,
    /// Each block with what diverts it; the diverter goes before the ports are free again.
    blocks: Mutex<Vec<(L4Kind, Diverter, OwnedSocket)>>,
    _echo: Diverter,
}

impl WinDivert {
    pub fn open(replies: Arc<Replies>, find: fn() -> io::Result<DriverFile>) -> io::Result<Self> {
        let out = Device::open(&Filter::nothing(), find)?;
        let echo = Device::open(&Filter::echo_and_errors(), find)?;
        Ok(WinDivert {
            _echo: Diverter::start(echo, Arc::clone(&replies))?,
            replies,
            find,
            out,
            blocks: Mutex::default(),
        })
    }
}

impl Wire for WinDivert {
    fn send(&self, packets: &[u8], count: usize) {
        let mut addresses = Vec::with_capacity(count);
        let mut rest = packets;
        while let Some((packet, more)) = split_packet(rest) {
            addresses.push(Address::outbound(packet));
            rest = more;
        }
        if let Err(error) = self.out.send(packets, &addresses) {
            tracing::debug!(%error, "bridge lost packets");
        }
    }

    fn reserve(&self, kind: L4Kind) -> io::Result<RangeInclusive<u16>> {
        let mut blocks = lock(&self.blocks);
        if blocks.iter().filter(|(of, ..)| *of == kind).count() >= MAX_BLOCKS {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        let (ports, held) = reserve_ports(kind)?;
        let device = Device::open(&Filter::ports(kind, &ports), self.find)?;
        let diverter = Diverter::start(device, Arc::clone(&self.replies))?;
        blocks.push((kind, diverter, held));
        Ok(ports)
    }
}

/// The first packet of several that lie back to back, and the others.
fn split_packet(packets: &[u8]) -> Option<(&[u8], &[u8])> {
    let field = |at: usize| -> Option<usize> {
        let pair = packets.get(at..at + 2)?.try_into().ok()?;
        Some(usize::from(u16::from_be_bytes(pair)))
    };
    let len = match packets.first()? >> 4 {
        4 => field(2)?,
        6 => IPV6_HEADER + field(4)?,
        _ => 0,
    };
    (len > 0).then(|| packets.split_at_checked(len))?
}

/// Takes a block of ports that no other program can then get. Its socket holds it.
fn reserve_ports(kind: L4Kind) -> io::Result<(RangeInclusive<u16>, OwnedSocket)> {
    let (sort, protocol) = match kind {
        L4Kind::Udp => (SOCK_DGRAM, IPPROTO_UDP),
        _ => (SOCK_STREAM, IPPROTO_TCP),
    };
    let mut data = WSADATA::default();
    // SAFETY: `data` is writable; further calls after the first only count up.
    let started = unsafe { WSAStartup(0x202, &mut data) };
    if started != 0 {
        return Err(io::Error::from_raw_os_error(started));
    }
    // SAFETY: no pointers are passed.
    let raw = unsafe { socket(i32::from(AF_INET), sort, protocol) };
    if raw == INVALID_SOCKET {
        // SAFETY: no pointers are passed.
        return Err(io::Error::from_raw_os_error(unsafe { WSAGetLastError() }));
    }
    // SAFETY: the call above made the socket, and nothing else owns it.
    let held = unsafe { OwnedSocket::from_raw_socket(raw as RawSocket) };
    // INET_PORT_RANGE: any start, then the count.
    let wanted = [0u16, BLOCK_PORTS];
    // INET_PORT_RESERVATION_INSTANCE: the range, then a token.
    let mut got = [0u64; 2];
    let mut returned = 0;
    // SAFETY: both buffers are of the sizes given and outlive the call, which is synchronous
    // without an OVERLAPPED.
    let failed = unsafe {
        WSAIoctl(
            held.as_raw_socket() as usize,
            SIO_ACQUIRE_PORT_RESERVATION,
            wanted.as_ptr().cast(),
            size_of_val(&wanted) as u32,
            got.as_mut_ptr().cast(),
            size_of_val(&got) as u32,
            &mut returned,
            null_mut(),
            None,
        )
    };
    if failed != 0 {
        // SAFETY: no pointers are passed.
        return Err(io::Error::from_raw_os_error(unsafe { WSAGetLastError() }));
    }
    let [a, b, c, d, ..] = got[0].to_ne_bytes();
    let (start, count) = (u16::from_be_bytes([a, b]), u16::from_ne_bytes([c, d]));
    let end = start.checked_add(BLOCK_PORTS - 1);
    match end.filter(|_| start != 0 && count >= BLOCK_PORTS) {
        Some(end) => Ok((start..=end, held)),
        None => Err(io::Error::other("Windows reserved too few ports")),
    }
}

/// A thread that offers what arrives to the bridge, and gives the rest back to the host.
struct Diverter {
    device: Arc<Device>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Diverter {
    fn start(device: Device, replies: Arc<Replies>) -> io::Result<Self> {
        let device = Arc::new(device);
        let stop = Arc::new(AtomicBool::new(false));
        let (own, stopped) = (Arc::clone(&device), Arc::clone(&stop));
        let thread = std::thread::Builder::new()
            .name("honk-bridge".into())
            .spawn(move || divert(&own, &replies, &stopped))?;
        Ok(Diverter {
            device,
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Diverter {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let Some(thread) = self.thread.take() else {
            return;
        };
        // One cancellation may fall between two receives and miss both.
        while !thread.is_finished() {
            // SAFETY: `device` is open, and a null OVERLAPPED means all of its requests.
            unsafe { CancelIoEx(self.device.as_raw_handle(), null()) };
            std::thread::sleep(Duration::from_millis(1));
        }
        let _ = thread.join();
    }
}

fn divert(device: &Device, replies: &Replies, stop: &AtomicBool) {
    let mut packets = vec![0; BATCH_BYTES];
    let mut addresses = vec![Address::default(); BATCH_PACKETS];
    let mut delay = RETRY_DELAY;
    while !stop.load(Ordering::Acquire) {
        let (len, count) = match device.receive(&mut packets, &mut addresses) {
            Ok(received) => {
                delay = RETRY_DELAY;
                received
            }
            Err(_) if stop.load(Ordering::Acquire) => return,
            Err(error) => {
                if delay == RETRY_DELAY {
                    tracing::warn!(%error, "bridge cannot receive; bridged flows get no replies");
                }
                std::thread::sleep(delay);
                delay = (delay * 2).min(MAX_RETRY_DELAY);
                continue;
            }
        };
        let mut rest = packets.get_mut(..len).unwrap_or_default();
        for address in addresses.iter().take(count) {
            let Some(size) = split_packet(rest).map(|(packet, _)| packet.len()) else {
                break;
            };
            let (packet, more) = rest.split_at_mut(size);
            rest = more;
            if !replies.claim(packet, address.checksums_ok())
                && let Err(error) = device.send(packet, std::slice::from_ref(address))
            {
                tracing::debug!(%error, "bridge lost a packet of the host");
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use super::*;

    #[test]
    fn packets_back_to_back_come_apart() {
        let mut v4 = vec![0x45, 0, 0, 30];
        v4.resize(30, 4);
        let mut v6 = vec![0x60, 0, 0, 0, 0, 5];
        v6.resize(45, 6);
        let both = [v4.clone(), v6.clone()].concat();
        let (first, rest) = split_packet(&both).unwrap();
        assert_eq!(first, v4);
        assert_eq!(split_packet(rest), Some((&v6[..], &[][..])));
        assert_eq!(split_packet(&v6[..44]), None);
        assert_eq!(split_packet(&[]), None);
    }

    #[test]
    fn reserved_ports_are_a_block_that_nobody_else_can_bind() {
        for kind in [L4Kind::Tcp, L4Kind::Udp] {
            let (ports, held) = reserve_ports(kind).unwrap();
            assert_eq!(ports.len(), usize::from(BLOCK_PORTS));
            let address = (std::net::Ipv4Addr::UNSPECIFIED, *ports.start());
            let bind = || match kind {
                L4Kind::Udp => std::net::UdpSocket::bind(address).is_ok(),
                _ => std::net::TcpListener::bind(address).is_ok(),
            };
            assert!(!bind(), "{kind:?}");
            drop(held);
            assert!(bind(), "{kind:?}");
        }
    }
}
