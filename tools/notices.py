"""Collect applicable license texts from the locked Rust and font sources.

Run at the project root. The bundled Taffy file is from
https://github.com/DioxusLabs/taffy/blob/0064bd54cbe38bf1d8bcd6ec6ab0704d45fb048a/LICENSE
(the corresponding crate omits this file).
"""

import json
import subprocess
from pathlib import Path


def cargo(*args):
    return subprocess.check_output(["cargo", *args, "--locked"], encoding="utf-8")


def runtime():
    names = set()
    for target in [
        "aarch64-linux-android",
        "x86_64-linux-android",
        "aarch64-unknown-linux-ohos",
        "x86_64-unknown-linux-ohos",
        "wasm32-unknown-unknown",
    ]:
        tree = cargo(
            "tree",
            "--target",
            target,
            "--prefix",
            "none",
            "--edges",
            "normal,no-proc-macro",
            "--format",
            "{p}",
        )
        for line in tree.splitlines():
            name, version, *_ = line.split()
            names.add((name, version[1:]))
    meta = json.loads(cargo("metadata", "--format-version", "1"))
    return sorted(
        [p for p in meta["packages"] if p.get("source") and (p["name"], p["version"]) in names],
        key=lambda p: p["name"],
    )


def candidates(p):
    root = Path(p["manifest_path"]).parent
    return [
        f
        for f in root.iterdir()
        if f.is_file()
        and f.name.upper().startswith(
            ("LICENSE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE", "LICENCE")
        )
    ]


def read(path):
    return "\n".join(
        line.rstrip() for line in path.read_text(encoding="utf-8-sig").strip().splitlines()
    )


def main():
    crates = runtime()
    refs = {}
    texts = {}

    def add(label, path):
        text = read(path)
        if text not in texts:
            texts[text] = len(texts) + 1
        refs.setdefault(label, []).append(str(texts[text]))

    assets = Path("assets")
    for font in ["notosansmath", "notosanssc"]:
        add(
            "Pocket Sans derived from " + font + " (SIL OFL 1.1)",
            assets / "fonts" / (font + "-OFL.txt"),
        )
    roots = {p["name"]: Path(p["manifest_path"]).parent for p in crates}
    apache = roots["bytemuck"] / "LICENSE-APACHE"
    slint = roots["slint"] / "LICENSES" / "LicenseRef-Slint-Royalty-free-2.0.md"
    add("Rust standard library (Apache-2.0 option)", apache)
    for p in crates:
        name = p["name"]
        label = name + " " + p["version"]
        files = candidates(p)
        if "LicenseRef-Slint-Royalty-free-2.0" in p["license"]:
            add(label, slint)
        elif "Apache-2.0" in p["license"]:
            add(label, apache)
            if "AND Unicode-3.0" in p["license"]:
                add(label, roots[name] / "LICENSE-UNICODE")
        elif name == "taffy":
            assert p["version"] == "0.15.1"
            add(label, assets / "taffy-LICENSE.txt")
        elif name == "memchr":
            add(label, roots[name] / "LICENSE-MIT")
        else:
            assert len(files) == 1, (label, files)
            add(label, files[0])
        for f in files:
            if f.name.upper().startswith("NOTICE"):
                add(label, f)

    lines = [
        "Pocket CW | Third-party notices",
        "",
        "The numbers on each line refer to the license texts below.",
        "Rust package sources and exact versions are specified in Cargo.lock.",
        "The font is a modified, renamed subset of Noto Sans SC and Noto Sans Math.",
        "Slint: https://slint.dev",
        "",
    ]
    for label, idx in refs.items():
        lines.append("[" + ", ".join(idx) + "] " + label)
    for text, num in texts.items():
        lines.extend(["", "=" * 72, "[" + str(num) + "]", "", text])
    (assets / "NOTICE.txt").write_text("\n".join(lines) + "\n", encoding="utf8", newline="\n")
    print(len(crates), "runtime packages,", len(texts), "distinct license texts")


if __name__ == "__main__":
    main()
