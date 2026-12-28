//! Shared daemon launch validation and Tokio runtime assembly for `honk-box`.
//!
//! Pure helpers in this module run before any `-D` directory creation, config
//! merge, stdin read, temp file write, DB open, instance lock, device open, or
//! listener bind, and are shared by the unified `entry` and CLI dispatchers.

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

/// Logical OS platform for launch validation (explicit parameter enables pure
/// cross-platform unit tests on any host).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetPlatform {
    Unix,
    Windows,
}

impl TargetPlatform {
    pub(crate) const fn current() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Unix
        }
    }
}

#[derive(clap::ValueEnum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ConfigStoreArg {
    #[default]
    File,
    Db,
}

/// Selected daemon execution backend from the 9-row CLI matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackendKind {
    Userspace,
    MockEbpf,
    RealEbpf,
}

/// Inputs to [`select_backend`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BackendRequest {
    pub platform: TargetPlatform,
    pub has_ebpf_inbound: bool,
    pub mock_ebpf: bool,
    pub explicit_real_flags: bool,
    pub has_ebpf_cap: bool,
    pub has_mock_cap: bool,
}

/// Enforce the 9-row CLI backend selection matrix:
/// 1. Windows, no eBPF inbound, no mock, no real -> Userspace
/// 2. Windows, any, mock, any -> Reject
/// 3. Windows, any, no mock, real -> Reject
/// 4. Windows, eBPF inbound, no mock, no real -> Reject
/// 5. Unix, any, mock, real -> Reject
/// 6. Unix, no eBPF inbound, no mock, real -> Reject
/// 7. Unix, no eBPF inbound, mock or not, no real -> Userspace
/// 8. Unix, eBPF inbound, mock, no real -> MockEbpf if capable, else Reject
/// 9. Unix, eBPF inbound, no mock, real or not -> RealEbpf if capable, else Reject
pub(crate) fn select_backend(req: BackendRequest) -> Result<BackendKind> {
    match req.platform {
        TargetPlatform::Windows => {
            if req.mock_ebpf {
                bail!("--mock-ebpf is not supported on Windows");
            }
            if req.explicit_real_flags {
                bail!(
                    "real eBPF backend flags (-b/--bpf-object, --bpf-pin-root) are not supported on Windows"
                );
            }
            if req.has_ebpf_inbound {
                bail!("ebpf inbound is not supported on Windows (missing eBPF capability)");
            }
            Ok(BackendKind::Userspace)
        }
        TargetPlatform::Unix => {
            if req.mock_ebpf && req.explicit_real_flags {
                bail!("--mock-ebpf cannot be combined with -b/--bpf-object or --bpf-pin-root");
            }
            if !req.has_ebpf_inbound {
                if req.explicit_real_flags {
                    bail!(
                        "real eBPF backend flags (-b/--bpf-object, --bpf-pin-root) require an ebpf inbound"
                    );
                }
                return Ok(BackendKind::Userspace);
            }
            if req.mock_ebpf {
                if req.has_mock_cap {
                    Ok(BackendKind::MockEbpf)
                } else {
                    bail!(
                        "ebpf inbound with --mock-ebpf requires building honk-box with the 'core' feature"
                    );
                }
            } else if req.has_ebpf_cap {
                Ok(BackendKind::RealEbpf)
            } else {
                bail!(
                    "ebpf inbound requires building honk-box with the 'ebpf' feature (or pass --mock-ebpf)"
                );
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DaemonFlags {
    pub store: ConfigStoreArg,
    pub mock_ebpf: bool,
    pub explicit_bpf_object: bool,
    pub explicit_bpf_pin_root: bool,
    pub has_core_subcommand: bool,
    pub has_help_or_version: bool,
}

const KNOWN_CORE_SUBCOMMANDS: &[&str] = &[
    "android-check",
    "mode",
    "proxy",
    "delay",
    "reload",
    "config",
    "admin",
    "mcp",
];

pub(crate) fn takes_value(flag: &str) -> bool {
    matches!(
        flag,
        "-c" | "--config"
            | "-C"
            | "--config-directory"
            | "-D"
            | "--directory"
            | "--log-file"
            | "--data-dir"
            | "-b"
            | "--bpf-object"
            | "--bpf-pin-root"
            | "--store"
            | "--outbound"
            | "--tun-name"
            | "--tun-ip"
            | "--tun-dns"
            | "--url"
            | "-u"
            | "--so-mark"
            | "--out"
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlobalSourceFlag<'a> {
    Config(&'a str),
    ConfigDir(&'a str),
    Directory(&'a str),
}

/// Match an inline global source flag (`--config=val`, `-c=val`, `-cval`,
/// `--config-directory=val`, `-C=val`, `-Cval`, `--directory=val`, `-D=val`, `-Dval`).
pub(crate) fn match_inline_global_flag(
    arg: &str,
    allow_config: bool,
) -> Option<GlobalSourceFlag<'_>> {
    if let Some(val) = arg
        .strip_prefix("--directory=")
        .or_else(|| arg.strip_prefix("-D="))
        .or_else(|| arg.strip_prefix("-D").filter(|v| !v.is_empty()))
    {
        return Some(GlobalSourceFlag::Directory(val));
    }
    if let Some(val) = arg
        .strip_prefix("--config-directory=")
        .or_else(|| arg.strip_prefix("-C="))
        .or_else(|| arg.strip_prefix("-C").filter(|v| !v.is_empty()))
    {
        return Some(GlobalSourceFlag::ConfigDir(val));
    }
    if allow_config
        && let Some(val) = arg
            .strip_prefix("--config=")
            .or_else(|| arg.strip_prefix("-c="))
            .or_else(|| arg.strip_prefix("-c").filter(|v| !v.is_empty()))
    {
        return Some(GlobalSourceFlag::Config(val));
    }
    None
}

fn parse_store_value(val: &str) -> Result<ConfigStoreArg> {
    match val {
        "file" => Ok(ConfigStoreArg::File),
        "db" => Ok(ConfigStoreArg::Db),
        other => bail!("invalid value '{other}' for --store (expected 'file' or 'db')"),
    }
}

fn set_store(slot: &mut Option<ConfigStoreArg>, val: &str) -> Result<()> {
    let parsed = parse_store_value(val)?;
    if slot.replace(parsed).is_some() {
        bail!("duplicate --store flag is not allowed");
    }
    Ok(())
}

/// Parse daemon-relevant flags from `rest` (the tokens remaining after global
/// `-c`/`-C`/`-D`/`--disable-color` and the optional `run` subcommand).
pub(crate) fn parse_daemon_flags(rest: &[String]) -> Result<DaemonFlags> {
    let mut flags = DaemonFlags::default();
    let mut store: Option<ConfigStoreArg> = None;
    let mut after_double_dash = false;
    let mut i = 0;
    while i < rest.len() {
        let arg = rest[i].as_str();
        if after_double_dash {
            i += 1;
            continue;
        }
        if arg == "--" {
            after_double_dash = true;
            i += 1;
            continue;
        }
        match arg {
            "-h" | "--help" | "-v" | "-V" | "--version" => {
                flags.has_help_or_version = true;
            }
            "--mock-ebpf" => {
                flags.mock_ebpf = true;
            }
            "-b" | "--bpf-object" => {
                i += 1;
                if rest.get(i).is_none() {
                    bail!("missing value after {arg}");
                }
                flags.explicit_bpf_object = true;
            }
            "--bpf-pin-root" => {
                i += 1;
                if rest.get(i).is_none() {
                    bail!("missing value after --bpf-pin-root");
                }
                flags.explicit_bpf_pin_root = true;
            }
            "--store" => {
                i += 1;
                let Some(val) = rest.get(i) else {
                    bail!("missing value after --store");
                };
                set_store(&mut store, val)?;
            }
            other => {
                if let Some(val) = other.strip_prefix("--store=") {
                    set_store(&mut store, val)?;
                } else if other.starts_with("--bpf-object=")
                    || other.starts_with("-b=")
                    || (other.starts_with("-b") && other.len() > 2)
                {
                    flags.explicit_bpf_object = true;
                } else if other.starts_with("--bpf-pin-root=") {
                    flags.explicit_bpf_pin_root = true;
                } else if takes_value(other) {
                    i += 1;
                } else if !flags.has_core_subcommand
                    && !other.starts_with('-')
                    && KNOWN_CORE_SUBCOMMANDS.contains(&other)
                {
                    flags.has_core_subcommand = true;
                }
            }
        }
        i += 1;
    }
    flags.store = store.unwrap_or_default();
    Ok(flags)
}

fn is_blank_path(path: &Path) -> bool {
    path.as_os_str().is_empty() || path.to_str().is_some_and(|s| s.trim().is_empty())
}

/// Validate explicit backend flags (`--mock-ebpf`, `-b`/`--bpf-object`, `--bpf-pin-root`).
pub(crate) fn validate_backend_flags(flags: &DaemonFlags, platform: TargetPlatform) -> Result<()> {
    if platform == TargetPlatform::Windows {
        let mut unsupported = Vec::new();
        if flags.mock_ebpf {
            unsupported.push("--mock-ebpf");
        }
        if flags.explicit_bpf_object {
            unsupported.push("-b/--bpf-object");
        }
        if flags.explicit_bpf_pin_root {
            unsupported.push("--bpf-pin-root");
        }
        if !unsupported.is_empty() {
            bail!(
                "eBPF backend flags are not supported on Windows: {}",
                unsupported.join(", ")
            );
        }
    }

    if flags.mock_ebpf && (flags.explicit_bpf_object || flags.explicit_bpf_pin_root) {
        let mut conflicts = Vec::new();
        if flags.explicit_bpf_object {
            conflicts.push("-b/--bpf-object");
        }
        if flags.explicit_bpf_pin_root {
            conflicts.push("--bpf-pin-root");
        }
        bail!(
            "--mock-ebpf cannot be combined with {}",
            conflicts.join(" or ")
        );
    }

    Ok(())
}

/// Validate explicit config source requirements before any side effects.
pub(crate) fn validate_config_sources(
    config_paths: &[PathBuf],
    config_dirs: &[PathBuf],
    directory: Option<&Path>,
    flags: &DaemonFlags,
    platform: TargetPlatform,
) -> Result<()> {
    if config_paths.iter().any(|p| is_blank_path(p)) {
        bail!("empty path is not allowed for -c/--config");
    }
    if config_dirs.iter().any(|p| is_blank_path(p)) {
        bail!("empty path is not allowed for -C/--config-directory");
    }

    match flags.store {
        ConfigStoreArg::Db => {
            if !config_dirs.is_empty() {
                bail!(
                    "--store db requires a single explicit -c/--config <file> path and does not accept -C/--config-directory"
                );
            }
            if config_paths.is_empty() {
                if directory.is_some() {
                    bail!(
                        "--store db requires a single explicit -c/--config <file> path (-D/--directory alone is not accepted)"
                    );
                }
                bail!("--store db requires a single explicit -c/--config <file> path");
            }
            if config_paths.len() > 1 {
                bail!(
                    "--store db requires a single explicit -c/--config <file> path (got {})",
                    config_paths.len()
                );
            }
            if config_paths[0] == Path::new("stdin") {
                bail!("--store db requires a file path for -c/--config and does not accept stdin");
            }
        }
        ConfigStoreArg::File => {
            if platform == TargetPlatform::Windows
                && config_paths.is_empty()
                && config_dirs.is_empty()
            {
                if directory.is_some() {
                    bail!(
                        "on Windows, -D/--directory alone does not select a config file; pass explicit -c/--config or -C/--config-directory"
                    );
                }
                bail!("on Windows, an explicit -c/--config or -C/--config-directory is required");
            }
        }
    }

    Ok(())
}

/// Validate a daemon `run` invocation using pre-parsed global source opts and
/// remaining daemon args, before `-D` directory creation, merges, stdin reads,
/// DB open, locking, device open, or listener binding.
pub(crate) fn validate_daemon_launch(
    config_paths: &[PathBuf],
    config_dirs: &[PathBuf],
    directory: Option<&Path>,
    rest: &[String],
    platform: TargetPlatform,
) -> Result<()> {
    let flags = parse_daemon_flags(rest)?;
    if flags.has_help_or_version {
        return Ok(());
    }
    validate_backend_flags(&flags, platform)?;
    if !flags.has_core_subcommand {
        validate_config_sources(config_paths, config_dirs, directory, &flags, platform)?;
    }
    Ok(())
}

/// Validate raw `argv` (including `argv[0]`) directly inside `entry` so direct
/// callers cannot bypass `cli::dispatch_args`.
pub(crate) fn validate_raw_daemon_args(args: &[String], platform: TargetPlatform) -> Result<()> {
    let mut config_paths = Vec::new();
    let mut config_dirs = Vec::new();
    let mut directory = None;
    let mut rest = Vec::new();
    let mut saw_leading_token = false;
    let mut after_double_dash = false;

    let mut i = usize::from(!args.is_empty());
    while i < args.len() {
        let arg = args[i].as_str();
        if after_double_dash {
            rest.push(arg.to_owned());
            i += 1;
            continue;
        }
        if arg == "--" {
            after_double_dash = true;
            rest.push(arg.to_owned());
            i += 1;
            continue;
        }
        match arg {
            "--disable-color" => {}
            "run" if !saw_leading_token => {
                saw_leading_token = true;
            }
            "-c" | "--config" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    bail!("missing value after -c/--config");
                };
                config_paths.push(PathBuf::from(val));
            }
            "-C" | "--config-directory" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    bail!("missing value after -C/--config-directory");
                };
                config_dirs.push(PathBuf::from(val));
            }
            "-D" | "--directory" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    bail!("missing value after -D/--directory");
                };
                directory = Some(PathBuf::from(val));
            }
            other => match match_inline_global_flag(other, true) {
                Some(GlobalSourceFlag::Config(val)) => config_paths.push(PathBuf::from(val)),
                Some(GlobalSourceFlag::ConfigDir(val)) => config_dirs.push(PathBuf::from(val)),
                Some(GlobalSourceFlag::Directory(val)) => directory = Some(PathBuf::from(val)),
                None => {
                    rest.push(other.to_owned());
                    if takes_value(other) {
                        if let Some(val) = args.get(i + 1) {
                            i += 1;
                            rest.push(val.clone());
                        }
                    } else if !other.starts_with('-') {
                        saw_leading_token = true;
                    }
                }
            },
        }
        i += 1;
    }

    validate_daemon_launch(
        &config_paths,
        &config_dirs,
        directory.as_deref(),
        &rest,
        platform,
    )
}

/// Convert a config path to UTF-8 without panicking.
pub(crate) fn config_path_str(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| anyhow::anyhow!("config path '{}' is not valid UTF-8", path.display()))
}

/// Parse optional `TOKIO_WORKER_THREADS` override (`None` / invalid / `0` uses
/// the runtime default).
pub(crate) fn parse_worker_threads(raw: Option<&str>) -> Option<usize> {
    raw.and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&n| n > 0)
}

pub(crate) fn worker_threads_from_env() -> Option<usize> {
    let env_val = std::env::var("TOKIO_WORKER_THREADS").ok();
    parse_worker_threads(env_val.as_deref())
}

/// Build the Tokio runtime shared by `entry`'s gateway and userspace runners.
///
/// The gateway arm passes `allow_current_thread = false, android_default_clamp = true`
/// so its top-level future always executes on a worker thread and Android keeps
/// its `2..=4` default pool clamp. The userspace arm passes `true, false` so
/// `TOKIO_WORKER_THREADS=1` uses a current-thread runtime and other platforms
/// keep Tokio's default multi-thread sizing.
pub(crate) fn build_tokio_runtime(
    allow_current_thread: bool,
    android_default_clamp: bool,
) -> std::io::Result<tokio::runtime::Runtime> {
    match worker_threads_from_env() {
        Some(1) if allow_current_thread => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build(),
        Some(n) => tokio::runtime::Builder::new_multi_thread()
            .worker_threads(n)
            .enable_all()
            .build(),
        None => {
            let mut builder = tokio::runtime::Builder::new_multi_thread();
            if android_default_clamp && cfg!(target_os = "android") {
                builder.worker_threads(
                    std::thread::available_parallelism().map_or(4, |cpus| cpus.get().clamp(2, 4)),
                );
            }
            builder.enable_all().build()
        }
    }
}

/// Log fatal daemon errors consistently across both entrypoints before exiting.
pub(crate) fn log_fatal_result(result: Result<()>) -> Result<()> {
    if let Err(error) = &result {
        tracing::error!("fatal error, shutting down: {error:#}");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    fn p(path: &str) -> PathBuf {
        PathBuf::from(path)
    }

    #[test]
    fn windows_file_store_requires_explicit_config_source() {
        // No source -> Err
        assert!(validate_daemon_launch(&[], &[], None, &[], TargetPlatform::Windows).is_err());
        // -D alone -> Err
        let err = validate_daemon_launch(
            &[],
            &[],
            Some(Path::new("C:\\honk")),
            &[],
            TargetPlatform::Windows,
        )
        .unwrap_err();
        assert!(
            err.to_string().contains("-D/--directory")
                && err.to_string().contains("-c/--config")
                && err.to_string().contains("-C/--config-directory"),
            "{err}"
        );
        // Empty -c "" / -C "" -> Err
        assert!(validate_daemon_launch(&[p("")], &[], None, &[], TargetPlatform::Windows).is_err());
        assert!(
            validate_daemon_launch(&[p("   ")], &[], None, &[], TargetPlatform::Windows).is_err()
        );
        assert!(validate_daemon_launch(&[], &[p("")], None, &[], TargetPlatform::Windows).is_err());
        // Valid explicit sources -> Ok
        assert!(
            validate_daemon_launch(&[p("a.json")], &[], None, &[], TargetPlatform::Windows).is_ok()
        );
        assert!(
            validate_daemon_launch(&[], &[p("conf.d")], None, &[], TargetPlatform::Windows).is_ok()
        );
        assert!(
            validate_daemon_launch(
                &[p("a.json"), p("b.json")],
                &[],
                None,
                &[],
                TargetPlatform::Windows
            )
            .is_ok()
        );
        assert!(
            validate_daemon_launch(&[p("stdin")], &[], None, &[], TargetPlatform::Windows).is_ok()
        );
    }

    #[test]
    fn unix_file_store_preserves_defaults() {
        assert!(validate_daemon_launch(&[], &[], None, &[], TargetPlatform::Unix).is_ok());
        assert!(
            validate_daemon_launch(
                &[],
                &[],
                Some(Path::new("/etc/honk")),
                &[],
                TargetPlatform::Unix
            )
            .is_ok()
        );
        assert!(validate_daemon_launch(&[p("")], &[], None, &[], TargetPlatform::Unix).is_err());
        assert!(validate_daemon_launch(&[], &[p("")], None, &[], TargetPlatform::Unix).is_err());
    }

    #[test]
    fn db_store_requires_single_explicit_file_on_both_platforms() {
        for platform in [TargetPlatform::Unix, TargetPlatform::Windows] {
            for store_args in [s(&["--store", "db"]), s(&["--store=db"])] {
                assert!(validate_daemon_launch(&[], &[], None, &store_args, platform).is_err());
                assert!(
                    validate_daemon_launch(
                        &[],
                        &[],
                        Some(Path::new("/tmp/honk")),
                        &store_args,
                        platform
                    )
                    .is_err()
                );
                assert!(
                    validate_daemon_launch(&[p("stdin")], &[], None, &store_args, platform)
                        .is_err()
                );
                assert!(
                    validate_daemon_launch(&[], &[p("conf.d")], None, &store_args, platform)
                        .is_err()
                );
                assert!(
                    validate_daemon_launch(
                        &[p("a.json"), p("b.json")],
                        &[],
                        None,
                        &store_args,
                        platform
                    )
                    .is_err()
                );
                assert!(
                    validate_daemon_launch(&[p("a.json")], &[], None, &store_args, platform)
                        .is_ok()
                );
            }
        }
    }

    #[test]
    fn backend_flag_conflicts_and_windows_rejections() {
        for platform in [TargetPlatform::Unix, TargetPlatform::Windows] {
            // --mock-ebpf + --bpf-pin-root (including default value) -> Err
            let err = validate_daemon_launch(
                &[p("a.json")],
                &[],
                None,
                &s(&["--mock-ebpf", "--bpf-pin-root", "/sys/fs/bpf"]),
                platform,
            )
            .unwrap_err();
            assert!(err.to_string().contains("--bpf-pin-root"), "{err}");

            // --mock-ebpf + --bpf-pin-root=/foo -> Err
            assert!(
                validate_daemon_launch(
                    &[p("a.json")],
                    &[],
                    None,
                    &s(&["--mock-ebpf", "--bpf-pin-root=/foo"]),
                    platform
                )
                .is_err()
            );

            // --mock-ebpf + --bpf-object / -b -> Err
            for obj_args in [
                s(&["--mock-ebpf", "--bpf-object", "foo.o"]),
                s(&["--mock-ebpf", "--bpf-object=foo.o"]),
                s(&["--mock-ebpf", "-b", "foo.o"]),
                s(&["--mock-ebpf", "-b=foo.o"]),
                s(&["--mock-ebpf", "-bfoo.o"]),
            ] {
                let err = validate_daemon_launch(&[p("a.json")], &[], None, &obj_args, platform)
                    .unwrap_err();
                assert!(
                    err.to_string().contains("--bpf-object")
                        || err.to_string().contains("--mock-ebpf"),
                    "{err}"
                );
            }
        }

        // Windows rejects each of the three flags even alone.
        for args in [
            s(&["--mock-ebpf"]),
            s(&["-b", "foo.o"]),
            s(&["--bpf-object", "foo.o"]),
            s(&["--bpf-pin-root", "/sys/fs/bpf"]),
        ] {
            assert!(
                validate_daemon_launch(&[p("a.json")], &[], None, &args, TargetPlatform::Windows)
                    .is_err(),
                "expected Windows rejection for {args:?}"
            );
        }

        // Unix accepts --mock-ebpf alone.
        assert!(
            validate_daemon_launch(
                &[p("a.json")],
                &[],
                None,
                &s(&["--mock-ebpf"]),
                TargetPlatform::Unix
            )
            .is_ok()
        );
    }

    #[test]
    fn raw_daemon_args_and_subcommands_validate_correctly() {
        assert!(
            validate_raw_daemon_args(&s(&["honk-box", "--store", "db"]), TargetPlatform::Unix)
                .is_err()
        );
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "-c", "a.json", "--store", "db"]),
                TargetPlatform::Unix
            )
            .is_ok()
        );
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "run", "--store", "db", "-c", "a.json"]),
                TargetPlatform::Windows
            )
            .is_ok()
        );
        // Core subcommands skip daemon -c source requirement on Unix.
        assert!(
            validate_raw_daemon_args(
                &s(&[
                    "honk-box", "--store", "db", "config", "export", "--out", "x.json"
                ]),
                TargetPlatform::Unix
            )
            .is_ok()
        );
        // Value of --data-dir is not mistaken for a subcommand.
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "--store", "db", "--data-dir", "reload"]),
                TargetPlatform::Unix
            )
            .is_err()
        );
        // Help/version bypass source requirement even on Windows.
        assert!(
            validate_raw_daemon_args(&s(&["honk-box", "--help"]), TargetPlatform::Windows).is_ok()
        );
        assert!(
            validate_raw_daemon_args(&s(&["honk-box", "run", "-h"]), TargetPlatform::Windows)
                .is_ok()
        );
        assert!(validate_raw_daemon_args(&s(&["honk-box", "-v"]), TargetPlatform::Windows).is_ok());
    }

    #[test]
    fn invalid_store_and_missing_flag_values_fail_cleanly() {
        assert!(parse_daemon_flags(&s(&["--store", "bogus"])).is_err());
        assert!(parse_daemon_flags(&s(&["--store"])).is_err());
        assert!(parse_daemon_flags(&s(&["--store", "db", "--store", "file"])).is_err());
        assert!(parse_daemon_flags(&s(&["--store=db", "--store=file"])).is_err());
        assert!(parse_daemon_flags(&s(&["--store", "db", "--store", "db"])).is_err());
        assert!(parse_daemon_flags(&s(&["--bpf-object"])).is_err());
        assert!(parse_daemon_flags(&s(&["-b"])).is_err());
        assert!(parse_daemon_flags(&s(&["--bpf-pin-root"])).is_err());
    }

    #[test]
    fn attached_short_flags_double_dash_and_value_skipping_in_raw_args() {
        // Attached short flags: -cstdin, -ca.json, -Cdir, -Ddir
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "--store", "db", "-cstdin"]),
                TargetPlatform::Unix
            )
            .is_err()
        );
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "--store", "db", "-ca.json"]),
                TargetPlatform::Windows
            )
            .is_ok()
        );
        assert!(
            validate_raw_daemon_args(&s(&["honk-box", "-Cdir"]), TargetPlatform::Windows).is_ok()
        );
        assert!(
            validate_raw_daemon_args(&s(&["honk-box", "-Ddir"]), TargetPlatform::Windows).is_err()
        );
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "--store", "db", "-Cdir"]),
                TargetPlatform::Unix
            )
            .is_err()
        );
        // After `--`, `-c a.json` does not count as a global config source.
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "run", "--", "-c", "a.json"]),
                TargetPlatform::Windows
            )
            .is_err()
        );
        // Value of `--data-dir` is skipped so `-c` is not treated as a global flag.
        assert!(
            validate_raw_daemon_args(
                &s(&["honk-box", "--data-dir", "-c", "a.json"]),
                TargetPlatform::Windows
            )
            .is_err()
        );
        // Duplicate --store fails even in raw daemon args.
        assert!(
            validate_raw_daemon_args(
                &s(&[
                    "honk-box", "-c", "a.json", "--store", "db", "--store", "file"
                ]),
                TargetPlatform::Unix
            )
            .is_err()
        );
    }

    #[test]
    fn select_backend_covers_all_nine_matrix_rows_and_missing_caps() {
        let req = |platform,
                   has_ebpf_inbound,
                   mock_ebpf,
                   explicit_real_flags,
                   has_ebpf_cap,
                   has_mock_cap| {
            select_backend(BackendRequest {
                platform,
                has_ebpf_inbound,
                mock_ebpf,
                explicit_real_flags,
                has_ebpf_cap,
                has_mock_cap,
            })
        };

        // Row 1: Windows, no ebpf, no mock, no real -> Userspace
        assert_eq!(
            req(TargetPlatform::Windows, false, false, false, false, false).unwrap(),
            BackendKind::Userspace
        );
        // Row 2: Windows, any, mock, any -> Reject
        for has_ebpf in [false, true] {
            for real in [false, true] {
                assert!(req(TargetPlatform::Windows, has_ebpf, true, real, true, true).is_err());
            }
        }
        // Row 3: Windows, any, no mock, real -> Reject
        for has_ebpf in [false, true] {
            assert!(req(TargetPlatform::Windows, has_ebpf, false, true, true, true).is_err());
        }
        // Row 4: Windows, ebpf, no mock, no real -> Reject
        assert!(req(TargetPlatform::Windows, true, false, false, true, true).is_err());
        // Row 5: Unix, any, mock, real -> Reject
        for has_ebpf in [false, true] {
            assert!(req(TargetPlatform::Unix, has_ebpf, true, true, true, true).is_err());
        }
        // Row 6: Unix, no ebpf, no mock, real -> Reject
        assert!(req(TargetPlatform::Unix, false, false, true, true, true).is_err());
        // Row 7: Unix, no ebpf, mock or not, no real -> Userspace (even with no mock/ebpf cap!)
        assert_eq!(
            req(TargetPlatform::Unix, false, false, false, false, false).unwrap(),
            BackendKind::Userspace
        );
        assert_eq!(
            req(TargetPlatform::Unix, false, true, false, false, false).unwrap(),
            BackendKind::Userspace
        );
        assert_eq!(
            req(TargetPlatform::Unix, false, true, false, true, true).unwrap(),
            BackendKind::Userspace
        );
        // Row 8: Unix, ebpf, mock, no real -> MockEbpf only if has_mock_cap
        assert_eq!(
            req(TargetPlatform::Unix, true, true, false, false, true).unwrap(),
            BackendKind::MockEbpf
        );
        assert!(req(TargetPlatform::Unix, true, true, false, false, false).is_err());
        // Row 9: Unix, ebpf, no mock, real or not -> RealEbpf only if has_ebpf_cap
        for real in [false, true] {
            assert_eq!(
                req(TargetPlatform::Unix, true, false, real, true, true).unwrap(),
                BackendKind::RealEbpf
            );
            assert!(req(TargetPlatform::Unix, true, false, real, false, true).is_err());
            assert!(req(TargetPlatform::Unix, true, false, real, false, false).is_err());
        }
    }

    #[test]
    fn worker_threads_parser_handles_valid_and_invalid_values() {
        assert_eq!(parse_worker_threads(Some("4")), Some(4));
        assert_eq!(parse_worker_threads(Some("1")), Some(1));
        assert_eq!(parse_worker_threads(Some(" 2 ")), Some(2));
        assert_eq!(parse_worker_threads(None), None);
        assert_eq!(parse_worker_threads(Some("0")), None);
        assert_eq!(parse_worker_threads(Some("bad")), None);
    }

    #[cfg(unix)]
    #[test]
    fn config_path_str_rejects_non_utf8_without_panicking() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt as _;
        let bad = Path::new(OsStr::from_bytes(b"bad-\xff.json"));
        assert!(config_path_str(bad).is_err());
        assert_eq!(config_path_str(Path::new("ok.json")).unwrap(), "ok.json");
    }
}
