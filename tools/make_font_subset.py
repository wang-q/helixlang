#!/usr/bin/env python3
"""Rebuild the built-in faces: printable ASCII cut from Noto Sans SC.

A figure with no font of its own is measured in these faces, and the golden
tests run without one. Printable ASCII is what `figures/*.hxs` print today;
anything else falls back to one em (0.55 em for ASCII without a glyph), which
is the width a CJK face gives it anyway.

Two faces come out of the same variable font: the regular cut every figure is
measured in, and the bold cut a run set in `bold` is measured in. The source is
a variable font, so the bold one is that font with the weight axis pinned at
700 — the same glyphs the renderer draws when the system has the family, only
measured from the file instead of guessed.

    python tools/make_font_subset.py
    python tools/make_font_subset.py --weight 700
    python tools/make_font_subset.py --source path/to/NotoSansSC-VF.ttf
"""

from __future__ import annotations

import argparse
from pathlib import Path

from fontTools import subset
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = Path(r"C:\Windows\Fonts\NotoSansSC-VF.ttf")
FONT_DIR = ROOT / "assets" / "fonts"
REGULAR_OUTPUT = FONT_DIR / "NotoSansSC-ascii.ttf"
BOLD_OUTPUT = FONT_DIR / "NotoSansSC-ascii-bold.ttf"

ASCII = "".join(chr(code) for code in range(0x20, 0x7F))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument(
        "--weight",
        type=int,
        default=None,
        help="pin the variable font's weight axis (700 writes the bold face)",
    )
    parser.add_argument(
        "--output",
        type=Path,
        default=None,
        help="where to write; defaults to the regular or bold asset for --weight",
    )
    args = parser.parse_args()

    if not args.source.exists():
        print(f"missing source font: {args.source}")
        return 1

    output = args.output or (REGULAR_OUTPUT if args.weight is None else BOLD_OUTPUT)

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ["DSIG"]

    font = subset.load_font(str(args.source), options)
    if args.weight is not None:
        instantiateVariableFont(font, {"wght": args.weight}, inplace=True)
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=ASCII)
    subsetter.subset(font)

    output.parent.mkdir(parents=True, exist_ok=True)
    subset.save_font(font, str(output), options)

    cmap = font.getBestCmap() or {}
    hmtx = font["hmtx"]
    missing = [
        ch
        for ch in ASCII
        if cmap.get(ord(ch)) is None or cmap[ord(ch)] not in hmtx.metrics
    ]
    print(f"{output} ({output.stat().st_size:,} bytes, {len(ASCII)} characters)")
    if missing:
        print(f"{len(missing)} characters have no glyph in the source font: {missing!r}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
