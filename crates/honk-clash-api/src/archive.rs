//! Unpacks a downloaded dashboard.

use std::io::{Read, Seek};
use std::path::{Path, PathBuf};

/// Extraction bounds: a small archive must not unpack into an unbounded tree.
pub(crate) const EXTRACT_LIMITS: ExtractLimits = ExtractLimits {
    bytes: 128 * 1024 * 1024,
    entries: 10_000,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct ExtractLimits {
    pub(crate) bytes: u64,
    pub(crate) entries: usize,
}

/// Extract a zip archive into `output`, stripping the single top-level
/// directory when every entry shares one (GitHub archives always do).
/// Entries with path-traversal components are skipped. An archive with more
/// than 10,000 entries or 128 MiB of content is refused; the caller removes
/// what was written.
pub fn extract_ui_zip(archive: impl Read + Seek, output: &Path) -> anyhow::Result<()> {
    extract_ui_zip_bounded(archive, output, EXTRACT_LIMITS)
}

pub(crate) fn extract_ui_zip_bounded(
    archive: impl Read + Seek,
    output: &Path,
    limits: ExtractLimits,
) -> anyhow::Result<()> {
    let mut archive = zip::ZipArchive::new(archive)?;
    if archive.len() > limits.entries {
        anyhow::bail!(
            "external UI archive has more than {} entries",
            limits.entries
        );
    }
    let mut remaining = limits.bytes;
    let names = archive
        .file_names()
        .map(|name| name.map(std::borrow::Cow::into_owned))
        .collect::<Result<Vec<String>, _>>()?;
    let trim_top = single_top_directory(&names);

    std::fs::create_dir_all(output)?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let name = file.name()?;
        let mut components: Vec<&str> = name.split('/').collect();
        if trim_top {
            components.remove(0);
        }
        // Reject traversal and empty components (zip-slip guard); on Windows
        // `C:` replaces the path and `name:stream` writes a hidden stream.
        if components
            .iter()
            .any(|c| c.is_empty() || *c == "." || *c == ".." || c.contains(['\\', ':']))
        {
            continue;
        }
        if components.is_empty() {
            continue;
        }
        let mut save_path = PathBuf::from(output);
        for component in components {
            save_path.push(component);
        }
        if let Some(parent) = save_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut out_file = std::fs::File::create(&save_path)?;
        // Counted as written: the declared size of an entry is not trusted.
        let written = std::io::copy(
            &mut (&mut file as &mut dyn Read).take(remaining + 1),
            &mut out_file,
        )?;
        remaining = remaining.checked_sub(written).ok_or_else(|| {
            anyhow::anyhow!("external UI archive expands past {} bytes", limits.bytes)
        })?;
    }
    Ok(())
}

/// `true` when every entry in the archive lives under the same top-level
/// directory (sing-box `zipIsInSingleDirectory`).
fn single_top_directory(names: &[String]) -> bool {
    let mut top: Option<&str> = None;
    for name in names {
        let mut parts = name.split('/');
        let Some(first) = parts.next() else {
            return false;
        };
        // An entry without a path separator sits at the archive root.
        if parts.next().is_none() {
            return false;
        }
        match top {
            None => top = Some(first),
            Some(t) if t != first => return false,
            _ => {}
        }
    }
    top.is_some()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Build an in-memory zip with the given (path, contents) entries.
    pub(crate) fn make_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, contents) in entries {
            writer.start_file(*name, options).unwrap();
            std::io::Write::write_all(&mut writer, contents).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn extract_strips_single_top_directory() {
        let zip_bytes = make_zip(&[
            ("dist/index.html", b"<html>zashboard</html>".as_slice()),
            ("dist/assets/app.js", b"console.log(1)".as_slice()),
        ]);
        let dir = tempfile::tempdir().unwrap();
        extract_ui_zip(std::io::Cursor::new(&zip_bytes), dir.path()).unwrap();

        assert_eq!(
            std::fs::read(dir.path().join("index.html")).unwrap(),
            b"<html>zashboard</html>"
        );
        assert_eq!(
            std::fs::read(dir.path().join("assets/app.js")).unwrap(),
            b"console.log(1)"
        );
        // The top-level archive directory must not appear.
        assert!(!dir.path().join("dist").exists());
    }

    #[test]
    fn names_that_mean_another_place_on_windows_are_skipped() {
        let zip_bytes = make_zip(&[
            ("dist/index.html", b"page".as_slice()),
            ("dist/C:/evil.dll", b"drive".as_slice()),
            ("dist/index.html:hidden", b"stream".as_slice()),
        ]);
        let dir = tempfile::tempdir().unwrap();
        extract_ui_zip(std::io::Cursor::new(&zip_bytes), dir.path()).unwrap();
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn extract_refuses_an_archive_that_expands_past_its_bounds() {
        let limits = ExtractLimits {
            bytes: 1024 * 1024,
            entries: 4,
        };
        let bomb = make_zip(&[("dist/zeros.bin", vec![0; 2 * 1024 * 1024].as_slice())]);
        assert!(bomb.len() < 64 * 1024, "the fixture compresses well");
        let dir = tempfile::tempdir().unwrap();
        let error =
            extract_ui_zip_bounded(std::io::Cursor::new(&bomb), dir.path(), limits).unwrap_err();
        assert!(error.to_string().contains("expands past"), "{error}");

        let many: Vec<(String, Vec<u8>)> = (0..5)
            .map(|index| (format!("dist/{index}.js"), vec![1]))
            .collect();
        let entries: Vec<(&str, &[u8])> = many
            .iter()
            .map(|(name, body)| (name.as_str(), body.as_slice()))
            .collect();
        let error =
            extract_ui_zip_bounded(std::io::Cursor::new(make_zip(&entries)), dir.path(), limits)
                .unwrap_err();
        assert!(error.to_string().contains("entries"), "{error}");
        assert!(
            extract_ui_zip_bounded(
                std::io::Cursor::new(make_zip(&entries[..4])),
                dir.path(),
                limits
            )
            .is_ok()
        );
    }

    #[test]
    fn extract_keeps_layout_without_single_top_directory() {
        let zip_bytes = make_zip(&[
            ("index.html", b"root".as_slice()),
            ("sub/page.js", b"sub".as_slice()),
        ]);
        let dir = tempfile::tempdir().unwrap();
        extract_ui_zip(std::io::Cursor::new(&zip_bytes), dir.path()).unwrap();
        assert_eq!(
            std::fs::read(dir.path().join("index.html")).unwrap(),
            b"root"
        );
        assert_eq!(
            std::fs::read(dir.path().join("sub/page.js")).unwrap(),
            b"sub"
        );
    }

    #[test]
    fn extract_skips_traversal_entries() {
        let zip_bytes = make_zip(&[
            ("top/../evil.txt", b"evil".as_slice()),
            ("top/ok.txt", b"ok".as_slice()),
        ]);
        let dir = tempfile::tempdir().unwrap();
        extract_ui_zip(std::io::Cursor::new(&zip_bytes), dir.path()).unwrap();
        assert!(!dir.path().join("evil.txt").exists());
        assert!(!dir.path().join("../evil.txt").exists());
        assert_eq!(std::fs::read(dir.path().join("ok.txt")).unwrap(), b"ok");
    }
}
