"""Exercise the installed app through Android taps and the accessibility tree.

Use an isolated, unlocked portrait emulator with a fresh install in the foreground.
The test changes calculator data, restarts the app and captures screenshots.
It never clears data or installs or removes a package.
"""

import argparse
import re
import subprocess
import time
import xml.etree.ElementTree as ET
from pathlib import Path

APP = "io.github.ann5t.pocketcw"
KEYS = (  # noqa: SIM905 - keep keys in the visual order printed on the keypad
    "ON ⌂ ▲ ︽ ☷ ↶ ◀ OK ▶ ︾ ⇧ 变 f(x) ▼ ▤ ••• 𝑥 ▤₋ √ □ⁿ □² logₐ "
    "(−) sin cos tan ( ) 7 8 9 ⌫ AC 4 5 6 × ÷ 1 2 3 + − 0 . ×10ⁿ 格式 EXE skin"
).split()
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--adb", default="adb")
parser.add_argument("--serial", required=True)
parser.add_argument("--output", type=Path, default=Path("artifacts/phone"))
opts = parser.parse_args()
assert re.fullmatch("emulator-[0-9]+", opts.serial), "Use a dedicated Android emulator"
opts.output.mkdir(parents=True, exist_ok=True)
count = 0
checks = 0


def adb(*args):
    return subprocess.check_output([opts.adb, "-s", opts.serial, *args], timeout=40)


def nodes():
    adb("shell", "uiautomator", "dump", "/sdcard/pocket-test.xml")
    xml = ET.fromstring(adb("exec-out", "cat", "/sdcard/pocket-test.xml"))
    items = [
        node.attrib
        for node in xml.iter("node")
        if node.get("package") == APP and node.get("content-desc")
    ]
    assert len(items) == len(KEYS) + 1, ("Incorrect button count", len(items))
    assert sum(b["clickable"] == "true" for b in items) == 49
    return items


def rect(node):
    return list(map(int, re.findall(r"\d+", node["bounds"])))


def positions():
    items = nodes()
    loc = {}
    for key, node in zip(KEYS, items):
        a, b, c, d = rect(node)
        loc[key] = ((a + c) // 2, (b + d) // 2)
    a, b, c, d = rect(items[-1])
    for n in range(12):
        loc[f"@{n}"] = (
            round(a + (c - a) * ((n % 3 + 0.5) / 3)),
            round(b + (d - b) * ((n // 3 % 2 + 0.5) / 2)),
        )
    return loc


def tap(sequence, expect=None, shot=None):
    global count, checks
    keys = sequence.split()
    if keys:
        for offset in range(0, len(keys), 12):
            chunk = keys[offset:offset + 12]
            cmd = "; ".join(f"input tap {loc[k][0]} {loc[k][1]}" for k in chunk)
            adb("shell", cmd)
        count += len(keys)
    if expect is not None:
        checks += 1
        for _ in range(3):
            text = nodes()[-1]["content-desc"].strip()
            if not text.endswith("计算中"):
                break
        print(count, sequence, "->", text.replace("\n", "/"), flush=True)
        if not (expect in text if expect in ("主屏幕", "计算") else text.endswith(expect)):
            capture("unexpected")
            raise AssertionError((sequence, expect, text))
    if shot:
        time.sleep(0.22)
        capture(shot)


def capture(name):
    (opts.output / (name + ".png")).write_bytes(adb("exec-out", "screencap", "-p"))


def orientation(name, value=None):
    # Older releases have set-user-rotation but no wm user-rotation query.
    if value is None:
        return adb("shell", "settings", "get", "system", name).decode().strip()
    action = ["delete", "system", name] if value == "null" else ["put", "system", name, value]
    adb("shell", "settings", *action)


def wait_layout(landscape):
    for _ in range(5):
        current = positions()
        # The LCD sits to the left of the number pad in landscape.
        if (current["@11"][0] < current["7"][0]) == landscape:
            return current
        time.sleep(0.4)
    raise AssertionError("Calculator failed to switch layout")


def restart():
    adb("shell", "am", "force-stop", APP)
    adb("shell", "am", "start", "-W", "-n", APP + "/.CalculatorActivity")
    time.sleep(0.4)


assert adb("shell", "settings", "get", "global", "airplane_mode_on").strip() == b"1"
loc = positions()
manual = Path(__file__).resolve().parents[1] / "tests" / "manual-keys.txt"
for line in manual.read_text(encoding="utf-8").splitlines():
    if line and not line.startswith("#"):
        keys, suffix, name = line.split("|")
        tap(keys, suffix if suffix in {"语法错误", "数学错误", "Home Calculate"} else " " + suffix, "manual-" + name)
tap("ON ⌂ @0 AC 6 ÷ 2 ( 1 + 2 ) EXE", " 1", "precedence")
tap("AC 1 ÷ ( 0 . 1 + 0 . 2 − 0 . 3 ) EXE", "数学错误")
tap("↶ ⌫ ⌫ 2 ) EXE", " 10")
tap("AC 1 ÷ ( √ 2 ▶ □² − 2 ) EXE", "数学错误")
tap("AC 1 ÷ ( 1 ×10ⁿ (−) 9 9 ▶ ) EXE", "1×10⁹⁹")
tap("AC ⇧ ÷ 𝑥 ▶ 1 ×10ⁿ 1 2 EXE", " 1")
tap("AC ⇧ × 𝑥 ▼ 0 ▲ 1 EXE", "0.5", "integral")
tap("AC 1 ▤₋ 2 ▶ + 1 ▤₋ 3 EXE", "5/6", "fraction")
tap("AC 3 + 5 EXE 变 ▼ ▼ OK OK AC ⇧ 6 × 2 EXE", " 16")
tap("AC f(x) ▼ ▼ OK 𝑥 □² + 1 EXE f(x) OK 3 ) EXE", " 10")
tap("AC sin 3 0 ) + √ 9 ▶ + 2 EXE", "11/2", "light")
tap("skin", "11/2", "dark")
restart()
tap("", "11/2", "restored")
tap("AC ⇧ 6 × 2 EXE", " 16")
tap("AC f(x) OK 3 ) EXE", " 10")
tap("⌂", "主屏幕", "home")
tap("@1 OK 1 EXE 2 EXE 3 EXE OK OK", " 2", "statistics")
tap("⌂ @2 ▼ ▼ OK 3 6 EXE 3 5 EXE (−) 2 EXE", "σ 必须大于 0")
tap("AC 2 EXE OK", "0.1760326634")
tap("⌂ @3 7 EXE 8 EXE ▲ ▲ ▶ ⇧ ( ⇧ 4 1 + 7 EXE ▲", "14", "sheet")
tap("⌂ @4 ••• ▼ OK OK", "x²+1")
tap("AC 𝑥 □² EXE ••• OK 1 EXE 3 1 EXE 1 EXE EXE", "表格范围超出 30 行")
tap("↶ ◀ 3 0 EXE EXE ⇧ ▼ ▶", "900", "table")
tap("⌂ @5 ▼ OK OK 1 EXE 1 ×10ⁿ 9 EXE 1 EXE EXE", "-1×10⁻⁹", "quadratic")
tap("EXE", "-1000000000")
tap("AC AC 1 EXE 2 EXE (−) 2 EXE EXE", "-1+√3", "exact-root")
tap("格式", "0.7320508076")
tap("格式 EXE", "-1-√3")
tap("⌂ ︾ @6 ▼ ▼ OK ▼ ▼ ▼ OK 1 EXE 0 EXE (−) 2 EXE 0 EXE 1 EXE EXE", "x = -1 或 x = 1")
tap("⌂ @7 ( 2 + 3 ⇧ 9 ) ( 4 − ⇧ 9 ) EXE", "11+10i")
tap("⌂ @8 (−) 1 EXE 格式", "FFFFFFFF")
tap("格式", "1" * 32)
tap("⌂ @9 ••• OK OK 2 EXE 1 EXE 1 EXE 1 EXE OK ▤ OK OK ⇧ □ⁿ EXE", "[1  -1]\n[-1  2]", "matrix")
tap("⌂ @10 ••• OK OK 1 EXE 2 EXE OK ••• ▼ OK OK 3 EXE 4 EXE OK ▤ OK OK + ▤ OK ▼ OK EXE", "[4  6]")
tap("⌂ @11 OK 3 EXE 8 EXE 1 2 EXE OK", "9/2")
tap("⌂ ︽ @0 AC 5 + 8 skin EXE", " 13")
tap("☷")
adb("shell", "input", "keyevent", "4")
tap("", "计算")
tap("AC 2 + 3 EXE", " 5")
auto_rotate = orientation("accelerometer_rotation")
rotation = orientation("user_rotation")
try:
    orientation("accelerometer_rotation", "0")
    orientation("user_rotation", "1")
    time.sleep(0.8)
    loc = wait_layout(True)
    tap("AC ▤₋ 1 ▼ ▤₋ 2 ▼ 3 EXE", "3/2", "landscape")
    adb("shell", "input", "keyevent", "KEYCODE_ESCAPE")
    adb("shell", "input", "text", "123+456")
    adb("shell", "input", "keyevent", "KEYCODE_ENTER")
    tap("", "123+456 579", "hardware")
finally:
    orientation("user_rotation", rotation)
    orientation("accelerometer_rotation", auto_rotate)
    time.sleep(0.8)
loc = wait_layout(False)
tap("", "123+456 579")
print(
    f"Passed {count} taps, {checks} checks, 12 modes, cold restart, rotation and hardware keys",
    flush=True,
)
