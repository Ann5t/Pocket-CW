"""Regenerate the small offline UI font with fontTools 4.69.

Inputs from https://github.com/google/fonts/tree/main/ofl :
notosanssc/NotoSansSC[wght].ttf and notosansmath/NotoSansMath-Regular.ttf.
Run from the checkout with both file names as arguments. Both fonts use OFL 1.1.
"""

import sys
from pathlib import Path

from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._c_m_a_p import CmapSubtable
from fontTools.varLib.instancer import instantiateVariableFont


def characters():
    # Include the square/exponent/symbol blocks used in calculated output.
    chars = {chr(i) for i in range(32, 127)}
    for lo, hi in [
        (0xA0, 0xFF),
        (0x391, 0x3D5),
        (0x2070, 0x209F),
        (0x2190, 0x21FF),
        (0x2200, 0x22FF),
    ]:
        chars.update(chr(i) for i in range(lo, hi + 1))
    chars.update(
        "⋅φλσθρπℏℓ°′″ℯ✓·… —–□■←→↔∠∫∑∏√≤≥≠⟨⟩∓∆△⟂≈ℝ⋮∞×÷𝑥𝑦𝑧𝑖𝑓𝑔𝑎𝑏𝑐𝑛𝑑±⁻ʳᵍ⌂◀▶▲▼⇧↶↺▸◉◯●◆◇↵▴▾‖‒−‾∣ⁿ"
    )
    for folder, ext in [("crates", "*.rs"), ("src", "*.rs"), ("ui", "*.slint")]:
        for path in Path(folder).rglob(ext):
            chars.update(path.read_text(encoding="utf8"))
    if len(sys.argv) == 4:
        chars.update(Path(sys.argv[3]).read_text(encoding="utf8"))
    return {ord(c) for c in chars if c.isprintable() or c == " "}


def make_font(src, math, chars, weight, name):
    base = TTFont(src, recalcTimestamp=False)
    other = TTFont(math, recalcTimestamp=False)
    # Subset first so instancing does not have to process every CJK glyph.
    opts = subset.Options()
    opts.name_IDs += [13, 14]
    opts.layout_features = []
    opts.hinting = False
    sub = subset.Subsetter(options=opts)
    sub.populate(unicodes=chars)
    sub.subset(base)
    instantiateVariableFont(base, {"wght": weight}, inplace=True)
    for tag in ("vmtx", "vhea", "VORG", "BASE", "VVAR"):
        if tag in base:
            del base[tag]
    cm = base.getBestCmap().copy()
    alt = other.getBestCmap()
    digits = dict(zip("⁰¹²³⁴⁵⁶⁷⁸⁹⁻ⁿʳᵍ₀₁₂₃₄₅₆₇₈₉ₐₙ₋", "0123456789−nrg0123456789an−"))
    for cp in sorted(chars):
        c = chr(cp)
        if c in digits:
            ref = base
            glyph = cm[ord(digits[c])]
            scale = 0.66
            dy = -125 if c in "₀₁₂₃₄₅₆₇₈₉ₐₙ₋" else 320
        elif cp in cm or cp not in alt:
            continue
        else:
            ref = other
            glyph = alt[cp]
            scale = base["head"].unitsPerEm / ref["head"].unitsPerEm
            dy = 0
        glyphs = ref.getGlyphSet()
        pen = DecomposingRecordingPen(glyphs)
        glyphs[glyph].draw(pen)
        out = TTGlyphPen(None)
        pen.replay(TransformPen(out, (scale, 0, 0, scale, 0, dy)))
        key = f"cw{cp:X}"
        base["glyf"][key] = out.glyph()
        w, lsb = ref["hmtx"].metrics[glyph]
        base["hmtx"][key] = round(w * scale), round(lsb * scale)
        cm[cp] = key
    # Compose the y accents used by the statistics menus. These precomposed
    # code points are not present in the two upstream fonts.
    for char, accent in [("ŷ", "\u0302"), ("ȳ", "\u0304")]:
        if ord(char) in cm:
            continue
        glyphs = base.getGlyphSet()
        letter, mark = cm[ord("y")], cm[ord(accent)]
        width, lsb = base["hmtx"].metrics[letter]
        bounds = base["glyf"][mark]
        bounds.recalcBounds(base["glyf"])
        dx = round((width - bounds.xMin - bounds.xMax) / 2)
        out = TTGlyphPen(None)
        for glyph, offset in [(letter, 0), (mark, dx)]:
            pen = DecomposingRecordingPen(glyphs)
            glyphs[glyph].draw(pen)
            pen.replay(TransformPen(out, (1, 0, 0, 1, offset, 0)))
        key = f"cw{ord(char):X}"
        base["glyf"][key] = out.glyph()
        base["hmtx"][key] = width, lsb
        cm[ord(char)] = key
    base["cmap"].tables = []
    for fmt, pid, eid in [(4, 3, 1), (12, 3, 10), (4, 0, 3), (12, 0, 4)]:
        table = CmapSubtable.newSubtable(fmt)
        table.platformID, table.platEncID, table.language = pid, eid, 0
        table.cmap = {cp: g for cp, g in cm.items() if fmt == 12 or cp <= 65535}
        base["cmap"].tables.append(table)
    nt = base["name"]
    for i in [1, 2, 3, 4, 6, 16, 17, 25]:
        nt.removeNames(nameID=i)
    for i, v in [
        (1, name),
        (2, "Regular"),
        (3, name + " 1.0"),
        (4, name),
        (6, name.replace(" ", "") + "-Regular"),
    ]:
        nt.setName(v, i, 3, 1, 0x409)
    nt.setName("Derived from Noto Sans SC and Noto Sans Math under OFL 1.1.", 10, 3, 1, 0x409)
    base["OS/2"].usWeightClass = 400
    base.save(f"assets/fonts/{name.replace(' ', '')}.ttf")
    print(name, len(cm), "glyphs")
    print(
        "Missing CJK:", "".join(chr(c) for c in sorted(chars - cm.keys()) if 0x4E00 <= c < 0x9FFF)
    )


if __name__ == "__main__":
    make_font(*sys.argv[1:3], characters(), 500, "Pocket Sans")
