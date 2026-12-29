#!/usr/bin/env python3
"""Rebuild the bundled faces: printable ASCII, twelve cuts.

A figure with no font of its own is measured in these faces, and the golden
tests run without one. Printable ASCII is what `figures/*.hxs` print today;
anything else falls back to one em (0.55 em for ASCII without a glyph), which
is the width a CJK face gives it anyway.

Three families, four cuts each:

- **upright**: Noto Sans SC and Noto Serif SC. The regular cut is what a figure
  is measured in; the bold cut is the same variable font with the weight axis
  pinned at 700, so it is the glyphs a renderer draws when the system has the
  family, only measured from the file instead of guessed.
- **leaning**: Arimo Italic and Tinos Italic. Neither CJK family has an italic
  face, and a slant is not a face: a browser invents one, resvg quietly sets
  the run upright, and one `.hxs` gives two pictures. These two are the metric
  twins of Arial Italic and Times New Roman Italic, advance for advance, so a
  run laid out here is drawn the same width wherever those faces exist, which
  is every Windows and macOS machine. Chinese characters in a leaning run stay
  in the upright CJK face.

- **mono**: Liberation Mono 2.1.5, renamed Hxs Mono for the ASCII subsets.
  Only SVG outlines use these files. Layout uses a fixed advance of 0.6 em.

    python tools/make_font_subset.py            # all twelve
    python tools/make_font_subset.py --list
    python tools/make_font_subset.py Tinos-ascii-italic

The upright sources are the variable fonts installed on the machine these were
first cut from; the leaning ones are fetched into `out/fonts/` on first use,
because neither is part of Windows.
"""

from __future__ import annotations

import argparse
import urllib.request
from pathlib import Path

from fontTools import subset
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = Path(__file__).resolve().parents[1]
FONT_DIR = ROOT / "crates/helixlang-figure/assets/fonts"
CACHE_DIR = ROOT / "out" / "fonts"
WINDOWS_FONTS = Path(r"C:\Windows\Fonts")

ASCII = "".join(chr(code) for code in range(0x20, 0x7F))

GOOGLE_FONTS = "https://api.github.com/repos/google/fonts/contents/ofl"
ARIMO_ITALIC = f"{GOOGLE_FONTS}/arimo/Arimo-Italic%5Bwght%5D.ttf"

# output name, source (a path, or a URL fetched into the cache), weight to pin
# Liberation Mono 2.1.5 supplies SVG outlines on the Courier grid.
MONO_DIR = Path("/usr/share/fonts/truetype/liberation")
FACES = (
    ("HxsMono-ascii.ttf", MONO_DIR / "LiberationMono-Regular.ttf", None),
    ("HxsMono-ascii-bold.ttf", MONO_DIR / "LiberationMono-Bold.ttf", None),
    ("HxsMono-ascii-italic.ttf", MONO_DIR / "LiberationMono-Italic.ttf", None),
    ("HxsMono-ascii-bold-italic.ttf", MONO_DIR / "LiberationMono-BoldItalic.ttf", None),
    ("NotoSansSC-ascii.ttf", WINDOWS_FONTS / "NotoSansSC-VF.ttf", None),
    ("NotoSansSC-ascii-bold.ttf", WINDOWS_FONTS / "NotoSansSC-VF.ttf", 700),
    ("NotoSerifSC-ascii.ttf", WINDOWS_FONTS / "NotoSerifSC-VF.ttf", None),
    ("NotoSerifSC-ascii-bold.ttf", WINDOWS_FONTS / "NotoSerifSC-VF.ttf", 700),
    ("Arimo-ascii-italic.ttf", ARIMO_ITALIC, 400),
    ("Arimo-ascii-bold-italic.ttf", ARIMO_ITALIC, 700),
    ("Tinos-ascii-italic.ttf", f"{GOOGLE_FONTS}/tinos/Tinos-Italic.ttf", None),
    (
        "Tinos-ascii-bold-italic.ttf",
        f"{GOOGLE_FONTS}/tinos/Tinos-BoldItalic.ttf",
        None,
    ),
)


def fetch(url: str) -> Path:
    """Download `url` into the cache once, and give back the local path.

    These are raw file bytes behind GitHub's contents API, which wants the
    `Accept` header below. The `raw.githubusercontent.com` address would be the
    shorter way to ask, and it is the one that a proxy is most likely to cut.
    """
    stem = url.rsplit("/", 1)[-1].split("%5B")[0]
    cached = CACHE_DIR / f"{Path(stem).stem}.ttf"
    if cached.exists():
        return cached
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github.raw",
            "User-Agent": "helixlang-make-font-subset",
        },
    )
    with urllib.request.urlopen(request) as response:
        cached.write_bytes(response.read())
    print(f"fetched {cached.relative_to(ROOT)}")
    return cached


def cut(name: str, source: Path | str, weight: int | None) -> int:
    output = FONT_DIR / name
    path = source if isinstance(source, Path) else fetch(source)
    if not path.exists():
        print(f"missing source font for {name}: {path}")
        return 1

    options = subset.Options()
    options.layout_features = ["*"]
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    options.notdef_outline = True
    options.recalc_bounds = True
    options.drop_tables += ["DSIG"]

    font = subset.load_font(str(path), options)
    if weight is not None:
        instantiateVariableFont(font, {"wght": weight}, inplace=True)
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(text=ASCII)
    if name.startswith("HxsMono-"):
        options.drop_tables.append("FFTM")
    subsetter.subset(font)
    if name.startswith("HxsMono-"):
        # Rename derivatives while retaining the original legal notices.
        for record in font["name"].names:
            if record.nameID in (1, 3, 4, 6, 16, 18, 21):
                renamed = record.toUnicode().replace("Liberation", "Hxs")
                record.string = renamed.encode(record.getEncoding())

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


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "names",
        nargs="*",
        help="which cuts to rebuild; every one that is not named, by default",
    )
    parser.add_argument("--list", action="store_true", help="print the names and stop")
    args = parser.parse_args()

    if args.list:
        for name, source, weight in FACES:
            print(f"{name:<30} {weight if weight is not None else '-':<4} {source}")
        return 0

    wanted = set(args.names)
    stems = {Path(name).stem for name, _, _ in FACES}
    unknown = wanted - stems
    if unknown:
        print(f"no such cut: {', '.join(sorted(unknown))}")
        return 1

    for name, source, weight in FACES:
        if wanted and Path(name).stem not in wanted:
            continue
        code = cut(name, source, weight)
        if code:
            return code
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
