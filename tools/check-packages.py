"""Inspect the distributed payloads, independently of the build tree."""

import argparse
import base64
import hashlib
import json
import re
import struct
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
ID = "io.github.ann5t.pocketcw"
ICON = (ROOT / "assets/icon.png").read_bytes()
NOTICE = (ROOT / "assets/NOTICE.txt").read_text(encoding="utf-8")
TARGETS = {"apk": ".apk", "hap": "-unsigned.hap", "html": ".html"}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def check_paths(data, name):
    for folder in (Path.home(), ROOT):
        # Check both separators for Windows cross-compiled libraries.
        for path in {str(folder), folder.as_posix()}:
            for encoding in ("utf-8", "utf-16-le"):
                require(path.encode(encoding) not in data, f"{name} includes a local path")


def library(data, machine, hap):
    require(data[:6] == b"\x7fELF\x02\x01", "expected a little-endian ELF64 library")
    require(struct.unpack_from("<H", data, 18)[0] == machine, "wrong ABI")
    (offset,) = struct.unpack_from("<Q", data, 32)
    size, count = struct.unpack_from("<HH", data, 54)
    segments = [struct.unpack_from("<IIQQQQQQ", data, offset + i * size) for i in range(count)]
    loads = [segment for segment in segments if segment[0] == 1]
    require(
        loads and all(s[7] >= 16384 and (s[2] - s[3]) % 16384 == 0 for s in loads),
        "incompatible load segment alignment",
    )
    require(VERSION.encode() in data, "unexpected native library version")
    if hap:
        names = ["napi_module_register", "libace_napi.z.so"]
    else:
        prefix = "Java_" + ID.replace(".", "_") + "_CalculatorActivity_native"
        names = [prefix + suffix for suffix in ("Init", "Draw", "Event", "State", "Key")]
    for symbol in names:
        require(symbol.encode() in data, f"missing platform binding {symbol}")


def archive(file, hap):
    with zipfile.ZipFile(file) as package:
        names = package.namelist()
        require(len(set(names)) == len(names), "duplicate entries")
        for name in names:
            check_paths(package.read(name), name)
        if hap:
            manifest = json.loads(package.read("module.json"))
            app = manifest["app"]
            require(app["bundleName"] == ID and app["versionName"] == VERSION, "wrong HAP identity")
            require(app["buildMode"] == "release" and not app["debug"], "debug HAP")
            permissions = {p["name"] for p in manifest["module"].get("requestPermissions", [])}
            require(permissions == {"ohos.permission.VIBRATE"}, "unexpected permissions")
            require(package.read("ets/modules.abc"), "ArkTS missing")
            icon, notice = "resources/base/media/icon.png", "resources/rawfile/NOTICE.txt"
        else:
            manifest = package.read("AndroidManifest.xml")
            require(
                all(
                    v.encode("utf-16-le") in manifest or v.encode() in manifest
                    for v in (ID, VERSION)
                ),
                "unexpected APK identity",
            )
            for encoding in ("utf-8", "utf-16-le"):
                require(
                    "android.permission.INTERNET".encode(encoding) not in manifest,
                    "network permission",
                )
            dex = package.read("classes.dex")
            require(
                b"CalculatorActivity;" in dex and b"android/webkit/WebView" not in dex,
                "wrong Android host",
            )
            icon, notice = "res/drawable-nodpi-v4/icon.png", "assets/NOTICE.txt"
        require(package.read(icon) == ICON, "wrong icon")
        require(
            package.read(notice).decode().splitlines() == NOTICE.splitlines(),
            "notice missing or stale",
        )
        prefix = "libs" if hap else "lib"
        for abi, machine in (("arm64-v8a", 183), ("x86_64", 62)):
            library(package.read(f"{prefix}/{abi}/libpocketcw.so"), machine, hap)


def offline(file):
    text = file.read_text(encoding="utf-8")
    check_paths(text.encode(), file.name)
    require(NOTICE in text and base64.b64encode(ICON).decode() in text, "missing notices or icon")
    match = re.search(r'<script id="module" type="text/plain">([^<]+)</script>', text)
    require(match, "no embedded WASM")
    wasm = base64.b64decode(match[1], validate=True)
    require(wasm[:4] == b"\0asm" and VERSION.encode() in wasm, "wrong WASM payload")
    check_paths(wasm, "wasm")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dir", type=Path, default=ROOT / "dist")
    parser.add_argument("--only", nargs="+", choices=list(TARGETS), default=list(TARGETS))
    args = parser.parse_args()
    for target in args.only:
        path = args.dir / f"Pocket-CW-{VERSION}{TARGETS[target]}"
        if target == "html":
            offline(path)
        else:
            archive(path, target == "hap")
        print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name)
