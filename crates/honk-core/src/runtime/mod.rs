mod cli;
mod compiled;
mod ebpf_component;
mod gateway;
mod process;

use std::sync::OnceLock;

static ALLOCATOR_PURGE: OnceLock<fn()> = OnceLock::new();

/// Registers the binary's allocator-purge callback (e.g. jemalloc `arena.purge`
/// plus TUN chunk-pool trim) to run after startup and configuration reloads.
pub fn register_allocator_purge(purge: fn()) {
    let _ = ALLOCATOR_PURGE.set(purge);
}

pub(crate) fn reclaim_memory() {
    if let Some(purge) = ALLOCATOR_PURGE.get() {
        purge();
    }
}

pub use cli::{
    AdminCommand, ClashCommand, Cli, ConfigCommand, ConfigStore, handle_clash_command,
    handle_clash_command_with_native, preload_startup_btf,
};
#[cfg(test)]
pub(crate) use compiled::CompiledFeatures;
pub(crate) use gateway::report_runtime_admission_error;
#[cfg(all(test, feature = "clash_api"))]
pub(crate) use gateway::startup_clash_mode;
pub use gateway::*;
#[cfg(test)]
pub(crate) use gateway::{
    RotatingLogFile, open_state_db, prepare_nfqueue_startup, prepare_runtime_data_dir,
    prepare_runtime_data_dir_with_fallback,
};
#[cfg(all(test, feature = "ebpf"))]
pub(crate) use process::apply_memlock_rlimit;
#[cfg(test)]
pub(crate) use process::{
    TEST_INSTANCE_LOCK, acquire_instance_lock, acquire_instance_lock_file, publish_instance_pid,
    running_instance_pid,
};
pub(crate) use process::{raise_nofile_rlimit, total_memory_bytes};

#[cfg(test)]
#[path = "../startup_lifecycle_tests.rs"]
mod startup_lifecycle_tests;
