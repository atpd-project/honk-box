//! Unified `sing-box`-compatible management CLI for `honk-box`.
//!
//! Global flags (accepted before or after the subcommand):
//! - `-D, --directory <dir>`: create if missing and switch working directory
//! - `-c, --config <path>`: configuration file path (repeatable)
//! - `-C, --config-directory <dir>`: directory of `*.json` fragments (repeatable)
//! - `--disable-color`: disable ANSI color output
//!
//! Subcommands:
//! `run`, `check`, `format`, `merge`, `version`, `schema`,
//! `rule-set`, `generate`, `api`, `tools`.

mod api;
mod generate;
mod rule_set;
#[cfg(all(unix, feature = "ebpf"))]
pub(super) mod tool;

mod protocol_versions {
    include!(concat!(env!("OUT_DIR"), "/protocol_versions.rs"));
}

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use honk_config::Config;

use crate::launch;

/// Result of pre-dispatching `argv`:
/// - `Handled(Ok(()))` / `Handled(Err(_))`: management command finished; exit immediately.
/// - `Run(args)`: hand off `args` (with `-D` already applied and `-c`/`-C` merged) to the runtime.
pub enum Dispatch {
    Handled(Result<()>),
    Run(Vec<String>, Option<MergedConfig>),
}

/// The temporary file holding a merged configuration, secrets included; deleted on drop.
pub struct MergedConfig(PathBuf);

impl Drop for MergedConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[derive(Default, Debug)]
struct GlobalOpts {
    directory: Option<PathBuf>,
    config_paths: Vec<PathBuf>,
    config_dirs: Vec<PathBuf>,
    disable_color: bool,
}

const KNOWN_SUBCOMMANDS: &[&str] = &[
    "run", "check", "format", "merge", "version", "schema", "rule-set", "generate", "api", "tools",
];

pub fn dispatch_from_env() -> Dispatch {
    let args: Vec<String> = std::env::args().collect();
    dispatch_args(&args)
}

fn dispatch_args(args: &[String]) -> Dispatch {
    dispatch_args_for_platform(args, launch::TargetPlatform::current())
}

fn dispatch_args_for_platform(args: &[String], platform: launch::TargetPlatform) -> Dispatch {
    let program = args
        .first()
        .cloned()
        .unwrap_or_else(|| "honk-box".to_owned());
    let mut global = GlobalOpts::default();
    let mut subcommand: Option<String> = None;
    let mut rest: Vec<String> = Vec::new();

    let mut i = 1;
    let mut after_double_dash = false;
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
            "-D" | "--directory" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    return Dispatch::Handled(Err(anyhow::anyhow!(
                        "missing value after -D/--directory"
                    )));
                };
                global.directory = Some(PathBuf::from(val));
            }
            "--disable-color" => {
                global.disable_color = true;
            }
            "-c" | "--config"
                if subcommand.is_none() || is_config_subcommand(subcommand.as_deref()) =>
            {
                i += 1;
                let Some(val) = args.get(i) else {
                    return Dispatch::Handled(Err(anyhow::anyhow!(
                        "missing value after -c/--config"
                    )));
                };
                global.config_paths.push(PathBuf::from(val));
            }
            "-C" | "--config-directory" => {
                i += 1;
                let Some(val) = args.get(i) else {
                    return Dispatch::Handled(Err(anyhow::anyhow!(
                        "missing value after -C/--config-directory"
                    )));
                };
                global.config_dirs.push(PathBuf::from(val));
            }
            other if subcommand.is_none() && KNOWN_SUBCOMMANDS.contains(&other) => {
                subcommand = Some(other.to_owned());
            }
            other => {
                let allow_config =
                    subcommand.is_none() || is_config_subcommand(subcommand.as_deref());
                match launch::match_inline_global_flag(other, allow_config) {
                    Some(launch::GlobalSourceFlag::Directory(val)) => {
                        global.directory = Some(PathBuf::from(val));
                    }
                    Some(launch::GlobalSourceFlag::ConfigDir(val)) => {
                        global.config_dirs.push(PathBuf::from(val));
                    }
                    Some(launch::GlobalSourceFlag::Config(val)) => {
                        global.config_paths.push(PathBuf::from(val));
                    }
                    None => {
                        rest.push(other.to_owned());
                        if launch::takes_value(other)
                            && let Some(val) = args.get(i + 1)
                        {
                            i += 1;
                            rest.push(val.clone());
                        }
                    }
                }
            }
        }
        i += 1;
    }

    if matches!(subcommand.as_deref(), Some("run") | None) {
        if let Err(err) = launch::validate_daemon_launch(
            &global.config_paths,
            &global.config_dirs,
            global.directory.as_deref(),
            &rest,
            platform,
        ) {
            return Dispatch::Handled(Err(err));
        }
        if let Err(err) = apply_global_opts(&global) {
            return Dispatch::Handled(Err(err));
        }
        return match build_run_args(&program, &global, &rest, platform) {
            Ok((run_args, merged)) => Dispatch::Run(run_args, merged),
            Err(err) => Dispatch::Handled(Err(err)),
        };
    }

    if let Err(err) = apply_global_opts(&global) {
        return Dispatch::Handled(Err(err));
    }

    match subcommand.as_deref() {
        Some("check") => Dispatch::Handled(cmd_check(&global)),
        Some("format") => Dispatch::Handled(cmd_format(&global, &rest)),
        Some("merge") => Dispatch::Handled(cmd_merge(&global, &rest)),
        Some("version") => {
            cmd_version(&rest);
            Dispatch::Handled(Ok(()))
        }
        Some("schema") => {
            cmd_schema();
            Dispatch::Handled(Ok(()))
        }
        Some("rule-set") => Dispatch::Handled(rule_set::run_rule_set(&rest)),
        Some("generate") => Dispatch::Handled(generate::run(&rest)),
        Some("api") => Dispatch::Handled(api::run_api(&rest)),
        Some("tools") => Dispatch::Handled(api::run_tools(&rest)),
        _ => unreachable!(),
    }
}

fn is_config_subcommand(sub: Option<&str>) -> bool {
    matches!(sub, Some("run" | "check" | "format" | "merge"))
}

fn apply_global_opts(global: &GlobalOpts) -> Result<()> {
    if global.disable_color {
        // SAFETY: called at process startup before spawning any worker threads.
        unsafe { std::env::set_var("NO_COLOR", "1") };
    }
    if let Some(ref dir) = global.directory {
        if !dir.exists() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("create working directory {}", dir.display()))?;
            apply_sudo_ownership(dir);
        }
        std::env::set_current_dir(dir)
            .with_context(|| format!("change working directory to {}", dir.display()))?;
    }
    Ok(())
}

#[cfg(unix)]
fn apply_sudo_ownership(path: &Path) {
    let uid = std::env::var("SUDO_UID")
        .ok()
        .and_then(|v| v.parse::<u32>().ok());
    let gid = std::env::var("SUDO_GID")
        .ok()
        .and_then(|v| v.parse::<u32>().ok());
    if let (Some(uid), Some(gid)) = (uid, gid)
        && let Ok(c_path) = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
    {
        // SAFETY: `c_path` is a valid NUL-terminated path string.
        unsafe {
            let _ = libc::chown(c_path.as_ptr(), uid, gid);
        }
    }
}

#[cfg(not(unix))]
fn apply_sudo_ownership(_path: &Path) {}

fn read_config_source(path: &Path) -> Result<String> {
    if path == Path::new("stdin") {
        use std::io::Read as _;
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .context("read config from stdin")?;
        return Ok(buf);
    }
    std::fs::read_to_string(path).with_context(|| format!("read config {}", path.display()))
}

fn parse_jsonc_value(raw: &str, label: &Path) -> Result<serde_json::Value> {
    let cleaned = honk_config::strip_jsonc(raw);
    serde_json::from_str(&cleaned).with_context(|| format!("parse JSON {}", label.display()))
}

fn build_run_args(
    program: &str,
    global: &GlobalOpts,
    rest: &[String],
    platform: launch::TargetPlatform,
) -> Result<(Vec<String>, Option<MergedConfig>)> {
    let mut temporary = None;
    let mut out = Vec::with_capacity(rest.len() + 4);
    out.push(program.to_owned());
    let total_sources = global.config_paths.len() + global.config_dirs.len();
    let is_single_stdin = total_sources == 1
        && global.config_dirs.is_empty()
        && global.config_paths[0] == Path::new("stdin");
    if total_sources == 1 && global.config_dirs.is_empty() && !is_single_stdin {
        out.push("-c".to_owned());
        out.push(global.config_paths[0].to_string_lossy().into_owned());
    } else if total_sources > 1 || !global.config_dirs.is_empty() || is_single_stdin {
        let merged = merge_config_sources_strict(&global.config_paths, &global.config_dirs)?;
        let rendered = serde_json::to_string_pretty(&merged)?;
        let merged_path = write_merged_temp_config(&rendered)?;
        out.push("-c".to_owned());
        out.push(merged_path.0.to_string_lossy().into_owned());
        temporary = Some(merged_path);
    } else if global.directory.is_some()
        && platform == launch::TargetPlatform::Unix
        && launch::parse_daemon_flags(rest)?.store == launch::ConfigStoreArg::File
    {
        out.push("-c".to_owned());
        out.push("config.json".to_owned());
    }
    out.extend(rest.iter().cloned());
    Ok((out, temporary))
}

fn write_merged_temp_config(rendered: &str) -> Result<MergedConfig> {
    use std::io::Write as _;

    let merged_path =
        std::env::temp_dir().join(format!("honk-box-merged-{}.json", uuid::Uuid::new_v4()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600).custom_flags(libc::O_NOFOLLOW);
    }
    let mut file = opts
        .open(&merged_path)
        .with_context(|| format!("create merged config {}", merged_path.display()))?;
    let merged = MergedConfig(merged_path);
    let merged_path = &merged.0;
    file.write_all(rendered.as_bytes())
        .with_context(|| format!("write merged config {}", merged_path.display()))?;
    file.flush()
        .with_context(|| format!("flush merged config {}", merged_path.display()))?;
    Ok(merged)
}

fn collect_config_files(paths: &[PathBuf], dirs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    collect_config_files_inner(paths, dirs, true)
}

fn collect_config_files_inner(
    paths: &[PathBuf],
    dirs: &[PathBuf],
    allow_default_fallback: bool,
) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for p in paths {
        files.push(p.clone());
    }
    for dir in dirs {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
            .with_context(|| format!("read config directory {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
            .collect();
        entries.sort();
        files.extend(entries);
    }
    if files.is_empty() {
        if allow_default_fallback {
            files.push(PathBuf::from("config.json"));
        } else {
            bail!(
                "configured -c/--config or -C/--config-directory expanded to zero JSON config files"
            );
        }
    } else {
        // Align with sing-box: sort all collected config paths lexicographically so
        // merge precedence is deterministic and independent of CLI flag order.
        files.sort_by(|a, b| a.to_string_lossy().cmp(&b.to_string_lossy()));
    }
    Ok(files)
}

/// Deep-merge multiple JSON configuration files following `sing-box merge`
/// semantics (paths sorted globally; arrays concatenate in path order; objects
/// merge recursively; first file's scalar wins on conflict).
pub fn merge_config_sources(paths: &[PathBuf], dirs: &[PathBuf]) -> Result<serde_json::Value> {
    merge_config_files(collect_config_files(paths, dirs)?)
}

fn merge_config_sources_strict(paths: &[PathBuf], dirs: &[PathBuf]) -> Result<serde_json::Value> {
    merge_config_files(collect_config_files_inner(paths, dirs, false)?)
}

fn merge_config_files(files: Vec<PathBuf>) -> Result<serde_json::Value> {
    let mut merged = serde_json::Value::Object(serde_json::Map::new());
    for file in &files {
        let raw = read_config_source(file)?;
        let val = parse_jsonc_value(&raw, file)?;
        deep_merge(&mut merged, val);
    }
    Ok(merged)
}

fn deep_merge(dst: &mut serde_json::Value, src: serde_json::Value) {
    match (dst, src) {
        (serde_json::Value::Object(dst_map), serde_json::Value::Object(src_map)) => {
            for (k, v) in src_map {
                match dst_map.get_mut(&k) {
                    Some(existing) => deep_merge(existing, v),
                    None => {
                        dst_map.insert(k, v);
                    }
                }
            }
        }
        (serde_json::Value::Array(dst_arr), serde_json::Value::Array(mut src_arr)) => {
            dst_arr.append(&mut src_arr);
        }
        // Align with sing-box badjson.MergeJSON: destination (first file) scalar wins.
        (slot @ serde_json::Value::Null, replacement) => *slot = replacement,
        (_, _) => {}
    }
}

fn cmd_check(global: &GlobalOpts) -> Result<()> {
    let merged = merge_config_sources(&global.config_paths, &global.config_dirs)?;
    let text = serde_json::to_string(&merged)?;
    // Single strict pass: fail closed on legacy dae sections and unknown keys,
    // then parse and validate once. `check` runs before tracing is initialized,
    // so non-terminal parse diagnostics are printed here instead of logged.
    let mut diagnostics = Vec::new();
    let parsed = Config::check_sing_box_strict_with_diagnostics(&text, &mut diagnostics);
    for line in format_check_diagnostics(&diagnostics) {
        eprintln!("{line}");
    }
    let mut config = parsed.map_err(|e| {
        // The operator's own keys are safe to echo in the local CLI.
        let unknown = honk_config::config::unknown_sing_box_keys(&merged);
        if unknown.is_empty() {
            anyhow::anyhow!("{}", e.into_legacy())
        } else {
            anyhow::anyhow!("{} (keys: {})", e.into_legacy(), unknown.join(", "))
        }
    })?;
    if let Some(base_dir) = primary_config_base_dir(&global.config_paths, &global.config_dirs) {
        config.resolve_relative_rule_set_paths(&base_dir);
    }

    honk_core::box_runtime::admit_clash_api(&config)?;

    if let Some(certificate) = &config.certificate {
        // Relative paths are below it when the gateway runs.
        let data_dir = config.runtime().data_dir.trim();
        if config.has_ebpf_inbound() && !data_dir.is_empty() {
            let _ = honk_config::paths::set_data_dir(data_dir);
        }
        honk_transport::tls::configured_roots(certificate)?;
    }

    // Dry-run outbound reference check (sing-box `check` parity).
    let is_valid_outbound = |name: &str| {
        let trimmed = name.trim();
        trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("direct")
            || trimmed.eq_ignore_ascii_case("must_direct")
            || trimmed.eq_ignore_ascii_case("block")
            || config.nodes().any(|n| n.name == trimmed)
            || config.groups().any(|g| g.name == trimmed)
            || config.endpoints.iter().any(|e| e.tag() == trimmed)
    };
    for (idx, rule) in config.routing.rules.iter().enumerate() {
        if !is_valid_outbound(rule.outbound.as_str()) {
            bail!(
                "route.rules[{}].outbound '{}' references an undeclared outbound, group, or endpoint",
                idx + 1,
                rule.outbound.as_str()
            );
        }
    }
    if !is_valid_outbound(&config.routing.default_outbound) {
        bail!(
            "route.final '{}' references an undeclared outbound, group, or endpoint",
            config.routing.default_outbound
        );
    }

    // Dry-run compile router + local `.srs`/source rule-sets + BoxRuntime managers.
    let mut routing = config.routing.clone();
    for tag in stub_undownloaded_rule_sets(&mut routing.rule_set)? {
        eprintln!(
            "info [rule-set-not-downloaded] route.rule_set '{tag}': no local copy to check; `honk-box run` uses its cache or downloads it"
        );
    }
    honk_router::Router::from_config_with_modes(
        &routing,
        &config.experimental.clash_api.effective_modes(),
    )
    .map_err(|e| anyhow::anyhow!("route compilation failed: {e}"))?;
    honk_core::box_runtime::BoxRuntime::from_config(&config)
        .map_err(|e| anyhow::anyhow!("runtime assembly check failed: {e}"))?;

    println!(
        "OK: {} inbound(s), {} outbound node(s), {} group(s), {} endpoint(s), {} route rule(s), {} rule_set(s)",
        config.inbounds.len(),
        config.node_count(),
        config.group_count(),
        config.endpoints.len(),
        config.routing.rules.len(),
        config.routing.rule_set.len()
    );
    Ok(())
}

fn primary_config_base_dir(config_paths: &[PathBuf], config_dirs: &[PathBuf]) -> Option<PathBuf> {
    config_paths
        .first()
        .and_then(|path| path.parent())
        .filter(|parent| !parent.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .or_else(|| config_dirs.first().cloned())
}

/// `check` downloads nothing, so a remote rule set without a local file compiles
/// as an empty one. Returns the tags it replaced.
fn stub_undownloaded_rule_sets(
    rule_sets: &mut [honk_config::routing::RuleSetConfig],
) -> Result<Vec<String>> {
    let mut stubbed = Vec::new();
    for rule_set in rule_sets {
        let tag = rule_set.tag.trim().to_owned();
        let present = |path: &str| Path::new(&path.trim().replace("{tag}", &tag)).is_file();
        let both = !rule_set.path.trim().is_empty() && !rule_set.initial_path.trim().is_empty();
        if !rule_set.kind.eq_ignore_ascii_case("remote")
            || both
            || present(&rule_set.path)
            || present(&rule_set.initial_path)
        {
            continue;
        }
        honk_provider::rule_set_remote::remote_rule_set_url(rule_set, &tag)?;
        if !["binary", "source"]
            .iter()
            .any(|format| rule_set.format.eq_ignore_ascii_case(format))
        {
            bail!(
                "route.rule_set '{tag}': unsupported format '{}' (expected 'binary' or 'source')",
                rule_set.format
            );
        }
        rule_set.kind = "inline".to_owned();
        rule_set.rules.clear();
        stubbed.push(tag);
    }
    Ok(stubbed)
}

/// One line per non-terminal diagnostic; terminal findings are the
/// error `check` itself returns, so they are not repeated here.
fn format_check_diagnostics(
    diagnostics: &[honk_config::diagnostic::DetailedDiagnostic],
) -> Vec<String> {
    use honk_config::diagnostic::Severity;
    diagnostics
        .iter()
        .filter(|d| !d.terminal)
        .map(|d| {
            let severity = match d.severity {
                Severity::Info => "info",
                // Non-terminal: loading continues, so even error-severity
                // findings are reported as warnings, as in the log path.
                Severity::Warning | Severity::Error => "warning",
            };
            format!("{severity} [{}] {}: {}", d.code, d.setting, d.message)
        })
        .collect()
}

fn cmd_format(global: &GlobalOpts, args: &[String]) -> Result<()> {
    let write_in_place = args.iter().any(|a| a == "-w" || a == "--write");
    let files = collect_config_files(&global.config_paths, &global.config_dirs)?;
    for file in &files {
        let raw = read_config_source(file)?;
        let val = parse_jsonc_value(&raw, file)?;
        let mut formatted = serde_json::to_string_pretty(&val)?;
        formatted.push('\n');
        if write_in_place {
            std::fs::write(file, &formatted)
                .with_context(|| format!("write {}", file.display()))?;
        } else {
            print!("{formatted}");
        }
    }
    Ok(())
}

fn cmd_merge(global: &GlobalOpts, args: &[String]) -> Result<()> {
    let output = args.first().map(Path::new);
    let merged = merge_config_sources(&global.config_paths, &global.config_dirs)?;
    let mut rendered = serde_json::to_string_pretty(&merged)?;
    rendered.push('\n');
    match output {
        Some(p) if p.as_os_str() != "-" => {
            std::fs::write(p, &rendered).with_context(|| format!("write {}", p.display()))?;
        }
        _ => print!("{rendered}"),
    }
    Ok(())
}

fn cmd_version(args: &[String]) {
    let tags: &[&str] = &[
        #[cfg(feature = "ebpf")]
        "ebpf",
        #[cfg(feature = "quic")]
        "quic",
        #[cfg(feature = "naive_outbound")]
        "naive_outbound",
        #[cfg(feature = "wireguard")]
        "wireguard",
        #[cfg(feature = "cloudflared")]
        "cloudflared",
        #[cfg(feature = "grpc")]
        "grpc",
        #[cfg(feature = "reality")]
        "reality",
        #[cfg(feature = "clash_api")]
        "clash_api",
        #[cfg(feature = "v2ray_api")]
        "v2ray_api",
        #[cfg(feature = "tailscale")]
        "tailscale",
        #[cfg(feature = "mcp")]
        "mcp",
        #[cfg(feature = "acme")]
        "acme",
        #[cfg(all(unix, feature = "jemalloc"))]
        "jemalloc",
        #[cfg(windows)]
        "mimalloc",
    ];

    if args.iter().any(|a| a == "--json") {
        let protocols: Vec<serde_json::Value> = protocol_versions::PROTOCOL_CRATES
            .iter()
            .map(|p| {
                serde_json::json!({
                    "name": p.name,
                    "version": p.version,
                    "spec": if p.spec.is_empty() { None } else { Some(p.spec) },
                    "upstream_version": if p.upstream_version.is_empty() { None } else { Some(p.upstream_version) },
                })
            })
            .collect();
        let payload = serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "environment": format!("{}/{}", std::env::consts::OS, std::env::consts::ARCH),
            "tags": tags,
            "protocols": protocols,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).expect("version JSON")
        );
        return;
    }

    println!("honk-box version {}", env!("CARGO_PKG_VERSION"));
    println!(
        "Environment: {}/{}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!("Tags: {}", tags.join(","));
    println!("Protocols ({}):", protocol_versions::PROTOCOL_CRATES.len());
    for p in protocol_versions::PROTOCOL_CRATES {
        match (p.spec.is_empty(), p.upstream_version.is_empty()) {
            (false, false) => println!(
                "  {:<24} {:<8} ({}, upstream {})",
                p.name, p.version, p.spec, p.upstream_version
            ),
            (false, true) => println!("  {:<24} {:<8} ({})", p.name, p.version, p.spec),
            (true, false) => println!(
                "  {:<24} {:<8} (upstream {})",
                p.name, p.version, p.upstream_version
            ),
            (true, true) => println!("  {:<24} {}", p.name, p.version),
        }
    }
}

fn cmd_schema() {
    let schema = serde_json::json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "$id": "https://github.com/atpd-project/honk-box/schema.json",
        "title": "honk-box configuration",
        "type": "object",
        "properties": {
            "$schema": { "type": "string" },
            "log": { "type": "object" },
            "dns": { "type": "object" },
            "ntp": { "type": "object" },
            "certificate": { "type": "object" },
            "certificate_providers": { "type": "array" },
            "http_clients": { "type": "array" },
            "network_namespaces": { "type": "array" },
            "endpoints": { "type": "array" },
            "inbounds": { "type": "array" },
            "outbounds": { "type": "array" },
            "providers": { "type": "array" },
            "route": { "type": "object" },
            "services": { "type": "array" },
            "include": { "type": "array" },
            "experimental": { "type": "object" }
        }
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&schema).expect("schema JSON")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_crate_versions_are_populated() {
        assert_eq!(protocol_versions::PROTOCOL_CRATES.len(), 18);
        for p in protocol_versions::PROTOCOL_CRATES {
            assert!(
                p.name.starts_with("honk-proto-"),
                "unexpected crate name: {}",
                p.name
            );
            assert!(
                !p.version.is_empty(),
                "missing crate version for {}",
                p.name
            );
            assert!(!p.spec.is_empty(), "missing spec metadata for {}", p.name);
        }
        assert!(
            protocol_versions::PROTOCOL_CRATES
                .iter()
                .any(|p| p.name == "honk-proto-vless" && !p.upstream_version.is_empty())
        );
    }

    #[test]
    fn merges_multiple_config_fragments_like_sing_box() {
        let dir = std::env::temp_dir().join(format!("honk-box-merge-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("01-base.json");
        let b = dir.join("02-extra.json");
        std::fs::write(
            &a,
            r#"{
                "log": { "level": "info" },
                "outbounds": [{ "type": "direct", "tag": "direct" }],
                "route": { "rules": [{ "port": 443, "outbound": "direct" }], "final": "direct" }
            }"#,
        )
        .unwrap();
        std::fs::write(
            &b,
            r#"{
                "log": { "level": "debug" },
                "outbounds": [{ "type": "socks", "tag": "p1", "server": "127.0.0.1", "server_port": 1080 }],
                "route": { "rules": [{ "domain_suffix": "example.com", "outbound": "p1" }] }
            }"#,
        )
        .unwrap();
        let merged = merge_config_sources(&[], std::slice::from_ref(&dir)).unwrap();
        let cfg = Config::from_json_str(&serde_json::to_string(&merged).unwrap()).unwrap();
        // sing-box merge semantics: first file in sorted path order wins scalar conflicts.
        assert_eq!(cfg.log.effective_level(), "info");
        assert_eq!(cfg.node_count(), 1);
        assert_eq!(cfg.routing.rules.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn check_diagnostics_format_warnings_and_skip_terminal() {
        let sources = honk_config::diagnostic::DiagnosticSources::new(None);
        let warning = honk_config::diagnostic::DetailedDiagnostic::warning(
            "sample-warning",
            sources.root(),
            honk_config::diagnostic::SettingPath::new("experimental").field("runtime"),
            honk_config::diagnostic::SafeValue::Empty,
            "sample warning message",
        );
        let lines = format_check_diagnostics(std::slice::from_ref(&warning));
        assert_eq!(lines.len(), 1);
        assert!(lines[0].starts_with("warning [sample-warning] "));
        assert!(lines[0].contains("experimental.runtime"));

        let mut terminal = warning;
        terminal.terminal = true;
        assert!(format_check_diagnostics(&[terminal]).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn merged_temp_config_is_private_and_deleted_with_its_owner() {
        use std::os::unix::fs::PermissionsExt as _;

        let first = write_merged_temp_config(r#"{"log":{}}"#).unwrap();
        let second = write_merged_temp_config(r#"{"log":{}}"#).unwrap();
        assert_ne!(first.0, second.0);
        let mode = std::fs::metadata(&first.0).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let path = first.0.clone();
        drop(first);
        assert!(!path.exists());
        assert!(second.0.exists());
    }

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| (*v).to_owned()).collect()
    }

    #[test]
    fn dispatch_accepts_store_db_with_config_before_or_after_run() {
        for args in [
            argv(&["honk-box", "run", "--store", "db", "-c", "a.json"]),
            argv(&["honk-box", "-c", "a.json", "--store", "db"]),
            argv(&["honk-box", "-c", "a.json", "run", "--store=db"]),
        ] {
            match dispatch_args(&args) {
                Dispatch::Run(out, merged) => {
                    assert!(merged.is_none());
                    assert!(out.windows(2).any(|w| w == ["-c", "a.json"]), "{out:?}");
                }
                Dispatch::Handled(res) => {
                    panic!("expected Dispatch::Run for {args:?}, got {res:?}")
                }
            }
        }
    }

    #[test]
    fn dispatch_rejects_invalid_store_db_and_backend_flag_combinations() {
        for args in [
            argv(&["honk-box", "run", "--store", "db"]),
            argv(&["honk-box", "--store", "db", "-c", "stdin"]),
            argv(&["honk-box", "--store", "db", "-C", "conf.d"]),
            argv(&["honk-box", "--store", "db", "-c", "a.json", "-c", "b.json"]),
            argv(&[
                "honk-box",
                "-c",
                "a.json",
                "--mock-ebpf",
                "--bpf-pin-root",
                "/sys/fs/bpf",
            ]),
            argv(&[
                "honk-box",
                "-c",
                "a.json",
                "--mock-ebpf",
                "--bpf-object",
                "foo.o",
            ]),
        ] {
            match dispatch_args(&args) {
                Dispatch::Handled(Err(_)) => {}
                Dispatch::Handled(Ok(())) => {
                    panic!("expected error for {args:?}, got Ok")
                }
                Dispatch::Run(out, _) => {
                    panic!("expected error for {args:?}, got Run({out:?})")
                }
            }
        }
    }

    #[test]
    fn run_rejects_empty_config_directory_while_tools_keep_fallback() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("README.txt"), "not json").unwrap();
        let dir_str = dir.path().to_str().unwrap();

        match dispatch_args(&argv(&["honk-box", "run", "-C", dir_str])) {
            Dispatch::Handled(Err(err)) => {
                assert!(err.to_string().contains("zero JSON config files"), "{err}");
            }
            Dispatch::Handled(Ok(())) => panic!("expected error for empty -C dir"),
            Dispatch::Run(out, _) => panic!("expected error for empty -C dir, got {out:?}"),
        }

        let fallback = collect_config_files(&[], &[dir.path().to_path_buf()]).unwrap();
        assert_eq!(fallback, vec![PathBuf::from("config.json")]);
    }

    #[test]
    fn dispatch_handles_attached_short_flags_double_dash_and_value_skipping() {
        // Attached -cstdin rejected with --store db before any stdin read.
        match dispatch_args(&argv(&["honk-box", "--store", "db", "-cstdin"])) {
            Dispatch::Handled(Err(err)) => assert!(err.to_string().contains("stdin"), "{err}"),
            other => panic!(
                "expected Err for -cstdin with --store db, got {}",
                match other {
                    Dispatch::Handled(Ok(())) => "Ok".to_owned(),
                    Dispatch::Handled(Err(e)) => format!("Err({e})"),
                    Dispatch::Run(a, _) => format!("Run({a:?})"),
                }
            ),
        }
        // Attached -ca.json accepted with --store db.
        match dispatch_args(&argv(&["honk-box", "--store", "db", "-ca.json"])) {
            Dispatch::Run(out, merged) => {
                assert!(merged.is_none());
                assert!(out.windows(2).any(|w| w == ["-c", "a.json"]), "{out:?}");
            }
            Dispatch::Handled(res) => panic!("expected Run for -ca.json, got {res:?}"),
        }
        // Attached -Cdir rejected with --store db.
        assert!(matches!(
            dispatch_args(&argv(&["honk-box", "--store", "db", "-Cdir"])),
            Dispatch::Handled(Err(_))
        ));
        // Attached -Ddir rejected alone with --store db without creating dir.
        let nonexistent = tempfile::tempdir()
            .unwrap()
            .path()
            .join("should-not-exist-d-dir");
        let d_flag = format!("-D{}", nonexistent.display());
        assert!(matches!(
            dispatch_args(&argv(&["honk-box", "--store", "db", &d_flag])),
            Dispatch::Handled(Err(_))
        ));
        assert!(!nonexistent.exists());

        // `run -- -c a.json` keeps `-c a.json` verbatim in rest (not extracted as global config).
        match dispatch_args(&argv(&["honk-box", "run", "--", "-c", "a.json"])) {
            Dispatch::Handled(Err(err)) if cfg!(windows) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("-c/--config") && msg.contains("-C/--config-directory"),
                    "unexpected Windows error: {msg}"
                );
            }
            Dispatch::Run(out, merged) if !cfg!(windows) => {
                assert!(merged.is_none());
                assert_eq!(out, argv(&["honk-box", "--", "-c", "a.json"]));
            }
            Dispatch::Handled(res) => {
                panic!("unexpected Handled result for `run -- -c a.json`: {res:?}")
            }
            Dispatch::Run(out, _) => {
                panic!("unexpected Run result for `run -- -c a.json` on Windows: {out:?}")
            }
        }
        // `run -c a.json -- -c b.json` extracts only `a.json` and leaves `-- -c b.json` in rest.
        match dispatch_args(&argv(&[
            "honk-box", "run", "-c", "a.json", "--", "-c", "b.json",
        ])) {
            Dispatch::Run(out, merged) => {
                assert!(merged.is_none());
                assert_eq!(
                    out,
                    argv(&["honk-box", "-c", "a.json", "--", "-c", "b.json"])
                );
            }
            Dispatch::Handled(res) => {
                panic!("expected Run for `run -c a.json -- -c b.json`, got {res:?}")
            }
        }
        // `--outbound run` keeps `run` as value of `--outbound`, not a subcommand.
        match dispatch_args(&argv(&["honk-box", "-c", "a.json", "--outbound", "run"])) {
            Dispatch::Run(out, merged) => {
                assert!(merged.is_none());
                assert_eq!(
                    out,
                    argv(&["honk-box", "-c", "a.json", "--outbound", "run"])
                );
            }
            Dispatch::Handled(res) => panic!("expected Run for `--outbound run`, got {res:?}"),
        }
        // `--data-dir -c` keeps `-c` as value of `--data-dir`, not a global config flag.
        match dispatch_args(&argv(&["honk-box", "--store", "db", "--data-dir", "-c"])) {
            Dispatch::Handled(Err(_)) => {}
            Dispatch::Handled(Ok(())) => panic!("expected Err for --store db --data-dir -c"),
            Dispatch::Run(out, _) => {
                panic!("expected Err for --store db --data-dir -c, got Run({out:?})")
            }
        }
        // Duplicate `--store db --store file` is rejected before apply_global_opts.
        let dup_dir = tempfile::tempdir().unwrap().path().join("dup-store-dir");
        assert!(matches!(
            dispatch_args(&argv(&[
                "honk-box",
                "-D",
                dup_dir.to_str().unwrap(),
                "-c",
                "a.json",
                "--store",
                "db",
                "--store",
                "file",
            ])),
            Dispatch::Handled(Err(_))
        ));
        assert!(!dup_dir.exists());
    }

    #[test]
    fn windows_directory_alone_fails_before_creating_dir_and_gates_config_fallback() {
        let nonexistent = tempfile::tempdir()
            .unwrap()
            .path()
            .join("should-not-exist-win-d-dir");
        match dispatch_args_for_platform(
            &argv(&["honk-box", "run", "-D", nonexistent.to_str().unwrap()]),
            launch::TargetPlatform::Windows,
        ) {
            Dispatch::Handled(Err(err)) => {
                let msg = err.to_string();
                assert!(
                    msg.contains("-D/--directory")
                        && msg.contains("-c/--config")
                        && msg.contains("-C/--config-directory"),
                    "{msg}"
                );
            }
            Dispatch::Handled(Ok(())) => panic!("expected error for Windows -D alone"),
            Dispatch::Run(out, _) => panic!("expected error for Windows -D alone, got {out:?}"),
        }
        assert!(!nonexistent.exists());

        let global = GlobalOpts {
            directory: Some(nonexistent),
            ..GlobalOpts::default()
        };
        let (unix_file, _) =
            build_run_args("honk-box", &global, &[], launch::TargetPlatform::Unix).unwrap();
        assert_eq!(unix_file, argv(&["honk-box", "-c", "config.json"]));

        let (win_file, _) =
            build_run_args("honk-box", &global, &[], launch::TargetPlatform::Windows).unwrap();
        assert_eq!(win_file, argv(&["honk-box"]));

        let (unix_db, _) = build_run_args(
            "honk-box",
            &global,
            &argv(&["--store", "db"]),
            launch::TargetPlatform::Unix,
        )
        .unwrap();
        assert_eq!(unix_db, argv(&["honk-box", "--store", "db"]));
    }
}
