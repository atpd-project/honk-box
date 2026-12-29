#!/usr/bin/env python3
"""Render pure-English GitHub Release body from CHANGELOG.md."""
from pathlib import Path
import re
import subprocess
import sys


def git_prev_tag(tag: str) -> str:
    try:
        return subprocess.check_output(
            ["git", "describe", "--tags", "--abbrev=0", "--match", "v*", f"{tag}^"],
            text=True,
            stderr=subprocess.DEVNULL,
        ).strip()
    except subprocess.CalledProcessError:
        return ""


def main() -> None:
    if len(sys.argv) < 2 or len(sys.argv) > 3:
        sys.exit("usage: render-release-body.py <tag> [repo]")

    tag = sys.argv[1]
    repo = sys.argv[2] if len(sys.argv) == 3 else "atpd-project/honk-box"
    version = tag.removeprefix("v")

    changelog = Path("CHANGELOG.md").read_text(encoding="utf-8")
    match = re.search(
        rf"^## \[{re.escape(version)}\] - ([^\n]+)\n(.*?)(?=^## \[|^\[Unreleased\]:|\Z)",
        changelog,
        re.M | re.S,
    )
    if not match:
        sys.exit(f"error: CHANGELOG.md has no release section for {tag}")

    release_date = match.group(1).strip()
    body = match.group(2).strip()
    if not body:
        sys.exit(f"error: CHANGELOG.md section for {tag} is empty")

    stage = "Pre-release" if "-" in tag else "Release"
    prev = git_prev_tag(tag)
    compare_line = (
        f"**Full Changelog**: https://github.com/{repo}/compare/{prev}...{tag}"
        if prev
        else f"**Tag**: https://github.com/{repo}/releases/tag/{tag}"
    )

    output = f"""# honk-box {tag} ({stage} — {release_date})

## Release Artifacts

- **Linux (Static musl, `release-perf` LTO, unified eBPF + userspace)**:
  - **Tarballs**: `honk-box-linux-x86_64-musl.tar.gz`, `honk-box-linux-aarch64-musl.tar.gz`
  - **Debian / Ubuntu packages**: `honk-box-linux-x86_64.deb` (`amd64`), `honk-box-linux-aarch64.deb` (`arm64`)
    - Installs `/usr/bin/honk-box`, `/usr/lib/systemd/system/honk-box.service` (with `Alias=honk-box-server.service`), and `/etc/honk-box/config.json` (auto-migrates `/etc/honk-box/server.json` on upgrade from `honk-box-server`).
    - **Upgrade warning:** Replacing legacy `honk-box-server` stops and disables the old unit and does **not** auto-enable or auto-start `honk-box.service`; run `sudo systemctl enable --now honk-box` once after upgrading.
    - Quick install:
      ```bash
      sudo dpkg -i honk-box-linux-x86_64.deb
      sudo systemctl enable --now honk-box
      ```
- **Windows x86_64 (unified client + server, embedded Wintun & WinDivert)**: `honk-box-windows-x86_64.zip` (`honk-box.exe`)
- **Android ARM64 (eBPF)**: `honk-box-android-arm64.tar.gz`
- **Checksums**: Verify downloads with `sha256sum --ignore-missing -c SHA256SUMS`.

---

{body}

---

{compare_line} | [Documentation](https://github.com/{repo}/blob/{tag}/doc/README.md)
"""
    print(output, end="")


if __name__ == "__main__":
    main()
