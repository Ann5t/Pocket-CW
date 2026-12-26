"""Build a single local fallback file with the same Rust and Slint code."""

import argparse
import base64
import os
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOST = ROOT / "platforms/offline"
BINDINGS = ROOT / "build/wasm"


def base(file):
    return base64.b64encode(file.read_bytes()).decode("ascii")


def bundle():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf8"))["package"]["version"]
    text = (HOST / "index.html").read_text(encoding="utf8")
    notice = ROOT / "assets/NOTICE.txt"
    for name, value in [
        ("ICON", base(ROOT / "assets/icon.png")),
        ("WORKER", (HOST / "worker.js").read_text(encoding="utf8")),
        ("CLIENT", (HOST / "client.js").read_text(encoding="utf8")),
        ("BINDINGS", (BINDINGS / "pocketcw.js").read_text(encoding="utf8")),
        ("NOTICE", notice.read_text(encoding="utf8")),
        ("WASM", base(BINDINGS / "pocketcw_bg.wasm")),
    ]:
        marker = "__" + name + "__"
        assert text.count(marker) == 1, name
        assert "</script" not in value.lower()
        text = text.replace(marker, value)
    dest = ROOT / "dist" / f"Pocket-CW-{version}.html"
    dest.parent.mkdir(exist_ok=True)
    dest.write_text(text, encoding="utf8", newline="\n")
    print(dest, dest.stat().st_size, "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bindgen", default="wasm-bindgen")
    parser.add_argument(
        "--repack", action="store_true", help="reuse existing wasm and generated bindings"
    )
    args = parser.parse_args()
    if not args.repack:
        target = "wasm32-unknown-unknown"
        cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
        flags = "\x1f".join(
            [
                f"--remap-path-prefix={Path.home()}=/home/builder",
                f"--remap-path-prefix={cargo}=/cargo",
                f"--remap-path-prefix={ROOT}=/src",
            ]
        )
        env = dict(
            os.environ, CARGO_PROFILE_RELEASE_STRIP="debuginfo", CARGO_ENCODED_RUSTFLAGS=flags
        )
        subprocess.run(
            [
                "cargo",
                "rustc",
                "--locked",
                "--release",
                "--lib",
                "--target",
                target,
                "--crate-type",
                "cdylib",
            ],
            cwd=ROOT,
            check=True,
            env=env,
        )
        subprocess.run(
            [
                args.bindgen,
                "--target",
                "no-modules",
                "--out-dir",
                str(BINDINGS),
                "--no-typescript",
                "--out-name",
                "pocketcw",
                str(ROOT / "target" / target / "release/pocketcw.wasm"),
            ],
            check=True,
        )
    bundle()
