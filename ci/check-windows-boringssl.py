#!/usr/bin/env python3
"""Fail when a Windows binary embeds a BoringSSL built without release flags.

cmake-rs drops /O2 and /DNDEBUG for MSVC unless CMAKE_GENERATOR is set. Without
NDEBUG, every BoringSSL assert() stores its source path as a UTF-16 string; error
reporting stores the same paths as ASCII in any build.

Exit codes: 0 clean, 1 assertions found, 2 could not run.
"""

import re
import sys
from pathlib import Path

ASCII_PATH = re.compile(rb"boringssl[\\/]+(?:ssl|crypto)[\\/]")
WIDE_NAME = "boringssl".encode("utf-16-le")


def check(image: bytes) -> tuple[int, str]:
    if not ASCII_PATH.search(image):
        return 2, "no BoringSSL source path found; nothing was checked"
    if asserts := image.count(WIDE_NAME):
        return 1, f"{asserts} BoringSSL assertion paths found; it was built without /O2 and /DNDEBUG (set CMAKE_GENERATOR)"
    return 0, "BoringSSL was built with release flags"


def self_check() -> None:
    path = r"D:\out\boringssl\ssl\ssl_lib.cc"
    assert check(b"")[0] == 2
    assert check(path.encode())[0] == 0
    assert check(path.replace("\\", "/").encode())[0] == 0
    assert check(path.encode() + path.encode("utf-16-le"))[0] == 1


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {sys.argv[0]} <honk-box.exe>", file=sys.stderr)
        return 2
    self_check()
    try:
        image = Path(sys.argv[1]).read_bytes()
    except OSError as error:
        print(f"::error::{error}")
        return 2
    code, message = check(image)
    print(f"::error::{sys.argv[1]}: {message}" if code else f"{sys.argv[1]}: {message}")
    return code


if __name__ == "__main__":
    sys.exit(main())
