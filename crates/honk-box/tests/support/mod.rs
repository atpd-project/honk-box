use std::net::TcpListener;
use std::sync::atomic::{AtomicU32, Ordering};

const FIRST: u32 = 10_000;
const PORTS_PER_PROCESS: u32 = 32;
const PROCESSES: u32 = 700;

/// A port for a program the test starts. It is below the range the system uses for port 0 and
/// for outgoing connections: a port from there can go to another test before the program binds
/// it. Test processes run side by side, so each starts at its own block.
pub fn free_port() -> u16 {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let block = std::process::id() % PROCESSES * PORTS_PER_PROCESS;
    for _ in 0..PROCESSES * PORTS_PER_PROCESS {
        let offset = block + NEXT.fetch_add(1, Ordering::Relaxed);
        let port = u16::try_from(FIRST + offset % (PROCESSES * PORTS_PER_PROCESS)).unwrap();
        if TcpListener::bind(("0.0.0.0", port)).is_ok() {
            return port;
        }
    }
    panic!("no free port");
}
