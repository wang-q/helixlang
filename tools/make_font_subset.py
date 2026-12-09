#!/usr/bin/env python3
"""Rebuild the built-in face: printable ASCII cut from Noto Sans SC.

A figure with no font of its own is measured in this face, and the golden tests
run without one. Printable ASCII is what `figures/*.hxs` print today; anything
else falls back to one em (0.55 em for ASCII without a glyph), which is the
width a CJK face gives it anyway.

    python tools/make_font_subset.py
    python tools/make_font_subset.py --source path/to/NotoSansSC-VF.ttf
"""

from __future__ import annotations

import argparse
from pathlib import Path

from fontTools import subset

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_SOURCE = Path(r"C:\Windows\Fonts\NotoSansSC-VF.ttf")
DEFAULT_OUTPUT = ROOT / "assets" / "fonts" / "NotoSansSC-ascii.ttf"

ASCII = "".join(chr(code) for code in range(0x20, 0x7F))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=DEFAULT_SOURCE)
    parser.add_argument("--output", type=Path, default=DEFAULT_OUTPUT)
    args = parser.parse_args()

    if not args.source.exists():
        print(f"missing source font: {args.source}")
        return 1

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ["DSIG"]

    font = subset.load_font(str(args.source), options)
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=ASCII)
    subsetter.subset(font)

    args.output.parent.mkdir(parents=True, exist_ok=True)
    subset.save_font(font, str(args.output), options)

    cmap = font.getBestCmap() or {}
    hmtx = font["hmtx"]
    missing = [
        ch
        for ch in ASCII
        if cmap.get(ord(ch)) is None or cmap[ord(ch)] not in hmtx.metrics
    ]
    print(f"{args.output} ({args.output.stat().st_size:,} bytes, {len(ASCII)} characters)")
    if missing:
        print(f"{len(missing)} characters have no glyph in the source font: {missing!r}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
