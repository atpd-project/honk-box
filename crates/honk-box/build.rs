use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rustc-check-cfg=cfg(honk_embedded_wintun)");
    println!("cargo:rerun-if-env-changed=HONK_WINTUN_DLL");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    if let Ok(raw_path) = env::var("HONK_WINTUN_DLL") {
        let src = PathBuf::from(raw_path.trim());
        if !src.as_os_str().is_empty() {
            println!("cargo:rerun-if-changed={}", src.display());
            let dst = out_dir.join("wintun.dll");
            fs::copy(&src, &dst).unwrap_or_else(|err| {
                panic!(
                    "failed to copy HONK_WINTUN_DLL '{}' to '{}': {err}",
                    src.display(),
                    dst.display()
                )
            });
            println!("cargo:rustc-cfg=honk_embedded_wintun");
        }
    }

    generate_protocol_versions(&out_dir);
}

#[derive(Default)]
struct ProtoManifest {
    name: String,
    version: String,
    spec: String,
    upstream_version: String,
}

fn parse_quoted_value(line: &str, key: &str) -> Option<String> {
    let (lhs, rhs) = line.split_once('=')?;
    if lhs.trim() != key {
        return None;
    }
    let val = rhs.trim();
    let stripped = val.strip_prefix('"')?.strip_suffix('"')?;
    Some(stripped.to_owned())
}

fn parse_proto_manifest(path: &Path) -> ProtoManifest {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read '{}': {err}", path.display()));
    let mut info = ProtoManifest::default();
    let mut section = "";
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line;
            continue;
        }
        match section {
            "[package]" => {
                if let Some(v) = parse_quoted_value(line, "name") {
                    info.name = v;
                } else if let Some(v) = parse_quoted_value(line, "version") {
                    info.version = v;
                }
            }
            "[package.metadata.upstream]" => {
                if let Some(v) = parse_quoted_value(line, "spec") {
                    info.spec = v;
                } else if let Some(v) = parse_quoted_value(line, "version") {
                    info.upstream_version = v;
                }
            }
            _ => {}
        }
    }
    info
}

fn generate_protocol_versions(out_dir: &Path) {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let proto_root = manifest_dir.join("..").join("protocol");
    println!("cargo:rerun-if-changed={}", proto_root.display());

    let mut manifests = Vec::new();
    if let Ok(entries) = fs::read_dir(&proto_root) {
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|entry| entry.path()))
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let cargo_toml = dir.join("Cargo.toml");
            if cargo_toml.is_file() {
                println!("cargo:rerun-if-changed={}", cargo_toml.display());
                let info = parse_proto_manifest(&cargo_toml);
                if !info.name.is_empty() {
                    manifests.push(info);
                }
            }
        }
    }

    let mut code = String::from(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct ProtocolCrateInfo {\n\
             pub name: &'static str,\n\
             pub version: &'static str,\n\
             pub spec: &'static str,\n\
             pub upstream_version: &'static str,\n\
         }\n\n\
         pub const PROTOCOL_CRATES: &[ProtocolCrateInfo] = &[\n",
    );
    for m in &manifests {
        let _ = writeln!(
            code,
            "    ProtocolCrateInfo {{ name: {:?}, version: {:?}, spec: {:?}, upstream_version: {:?} }},",
            m.name, m.version, m.spec, m.upstream_version
        );
    }
    code.push_str("];\n");

    let dst = out_dir.join("protocol_versions.rs");
    fs::write(&dst, code)
        .unwrap_or_else(|err| panic!("failed to write '{}': {err}", dst.display()));
}
