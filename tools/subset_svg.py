#!/usr/bin/env python3
"""Subset the fonts in one hxs --svg-embed SVG or HTML file with fontTools."""

import argparse
import base64
from io import BytesIO
from pathlib import Path
import re
from xml.etree import ElementTree

# Match only the CSS emitted by crates/helixlang-render/src/svg/embed.rs. Keep the original XML bytes
# around each payload, including escaped text and any nested math SVGs.
RULE = re.compile(
    r"@font-face\{font-family:(HxsFont[0-9]+);font-weight:[0-9]+;"
    r"font-style:(?:normal|italic);src:url\(data:font/(?:ttf|otf);base64,"
    r"([A-Za-z0-9+/=]+)\)\}"
)


def subset_file(payload, chars, woff2):
    from fontTools import subset
    from fontTools.ttLib import TTFont

    font = TTFont(BytesIO(base64.b64decode(payload, validate=True)), recalcTimestamp=False)
    if "OS/2" in font and font["OS/2"].fsType & 0x0100:
        raise ValueError("The font disallows subsetting")
    cmap = font.getBestCmap() or {}
    missing = set(map(ord, chars)) - cmap.keys()
    if missing:
        raise ValueError(f"Missing glyph for U+{min(missing):04X}")
    options = subset.Options()
    options.name_IDs = ["*"]
    options.name_languages = ["*"]
    cutter = subset.Subsetter(options=options)
    cutter.populate(text="".join(chars))
    cutter.subset(font)
    output = BytesIO()
    if woff2:
        from fontTools.ttLib import woff2 as codec

        if not codec.haveBrotli:
            raise ValueError("--woff2 requires fontTools with Brotli support")
        font.flavor = "woff2"
    font.save(output)
    return base64.b64encode(output.getvalue()).decode("ascii")


def rewrite(source, *, woff2=False):
    start = source.index("<svg")
    fragment = source[start:source.rindex("</svg>") + 6]
    root = ElementTree.fromstring(fragment)
    used = {}
    for node in root.iter("{http://www.w3.org/2000/svg}text"):
        family = node.get("font-family")
        used.setdefault(family, set()).update("".join(node.itertext()))
    rules = list(RULE.finditer(fragment))
    if not rules or {m[1] for m in rules} != set(used):
        raise ValueError("Expected matching font rules and text from hxs --svg-embed")
    parts = []
    cursor = 0
    for match in rules:
        header = source[cursor:start + match.start(2)]
        if woff2:
            header = header[:header.rindex("data:font/")] + "data:font/woff2;base64,"
        parts.append(header)
        parts.append(subset_file(match[2], sorted(used[match[1]]), woff2))
        cursor = start + match.end(2)
    parts.append(source[cursor:])
    return "".join(parts)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("-o", "--out", type=Path, required=True)
    parser.add_argument("--woff2", action="store_true", help="Compress subsets with Brotli")
    args = parser.parse_args()
    try:
        if args.out.resolve() == args.source.resolve() or (
            args.out.exists() and args.out.samefile(args.source)
        ):
            parser.error("Output would overwrite the input")
        result = rewrite(args.source.read_bytes().decode("utf-8"), woff2=args.woff2)
        args.out.write_bytes(result.encode("utf-8"))
    except (OSError, ValueError, ImportError, ElementTree.ParseError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
