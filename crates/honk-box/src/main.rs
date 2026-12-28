#![recursion_limit = "256"]

//! Unified `honk-box` cross-platform CLI entrypoint.
//!
//! Dispatches management subcommands via `cli::dispatch_from_env()` and routes
//! daemon runs through the single unified [`entry`] module, which enforces the
//! 9-row backend selection matrix across Windows, Linux userspace, mock eBPF,
//! and real eBPF builds.

mod cli;
#[cfg(any(windows, test))]
mod dll;
mod entry;
mod launch;
mod process;
mod route;

/// musl's stock malloc is slow under contention, and QUIC servers allocate per
/// packet; route Rust allocations through jemalloc when enabled on Unix.
#[cfg(all(unix, feature = "jemalloc"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

/// Keep jemalloc's peak anonymous RSS tight across burst-to-idle transitions.
#[cfg(all(feature = "jemalloc", target_os = "linux"))]
#[unsafe(export_name = "_rjem_malloc_conf")]
pub static MALLOC_CONF: &[u8] = b"narenas:2,dirty_decay_ms:250,muzzy_decay_ms:0,tcache_max:4096\0";

/// Returns unused chunk-pool buffers and jemalloc dirty pages to the OS after
/// startup or configuration reload.
pub(crate) fn purge_allocator_pages() {
    honk_tun::trim_pools();
    #[cfg(all(feature = "jemalloc", target_os = "linux"))]
    {
        unsafe extern "C" {
            fn _rjem_mallctl(
                name: *const libc::c_char,
                oldp: *mut libc::c_void,
                oldlenp: *mut libc::size_t,
                newp: *mut libc::c_void,
                newlen: libc::size_t,
            ) -> libc::c_int;
        }
        // SAFETY: `arena.4096.purge` (MALLCTL_ARENAS_ALL) takes no input/output
        // buffers and purges unused dirty pages across all jemalloc arenas.
        unsafe {
            let _ = _rjem_mallctl(
                c"arena.4096.purge".as_ptr(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            );
        }
    }
}

/// Windows UCRT HeapAlloc adds per-allocation overhead on high-rate QUIC `Bytes`
/// slices and small proxy buffers; mimalloc eliminates CRT heap lock/LFH cost.
#[cfg(windows)]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> anyhow::Result<()> {
    match cli::dispatch_from_env() {
        cli::Dispatch::Handled(res) => res,
        // `merged` lives until the run ends: a reload reads that file again.
        cli::Dispatch::Run(args, merged) => entry::run_with_args(args, merged.is_none()),
    }
}
