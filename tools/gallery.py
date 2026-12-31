#!/usr/bin/env python3
"""Extract the illustrated handbook and standalone drawings into data.js.

Each guide and case study example has a figure. Specification chapters may also have
standalone snippets. Only code followed by a named figure enters the handbook gallery.
tests/topics.rs checks the SVG digests and compiles the example in maintenance/figures.md
separately. This script needs no Rust toolchain.

    $ python tools/gallery.py --src docs
    $ python tools/gallery.py --src /path/to/helixlang-main/docs --check
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path
from urllib.parse import urlsplit

from figures import ILLUSTRATED, example_blocks, example_tables, figure_table
from handbook import ROOT, anchor, chapters, headings, title

DIRECTIVES = set("import draw each layer page".split())
CONSTRUCTORS = set(
    """line curve spline bend parabola brace row arc wedge rect circle ellipse grid
       text math chem latex point meet tree chart group edges paths svg boolean project usepic""".split()
)
TOKEN = re.compile(
    r"""//[^\n]*|q\((?:\\[\s\S]|[^\\)])*\)|@?(?:"[^"]*"|'[^']*'|\w+)|=>|\S"""
)


def statements_of(code):
    """Tags for visible directives and constructors, in first-use order."""
    words = [m[0] for m in TOKEN.finditer(code) if not m[0].startswith("//")]
    seen = []
    receiver = None
    loop = False
    neighbors = zip([";"] + words, words, words[1:] + [""])
    for i, (previous, name, after) in enumerate(neighbors):
        if name in (";", "{", "}"):
            receiver = None
            loop = False
        if name == "as":
            if loop:
                loop = False
                continue
        elif name in DIRECTIVES and previous in (";", "{", "}"):
            if after == "=>":
                continue
            loop = name == "each"
        elif name == "chart" and previous == ":" and i >= 3 and words[i - 3] == "draw":
            # A frame supplies the chart directly in "draw @frame:chart | ...".
            receiver = name
        elif name in CONSTRUCTORS and after == "(" and previous != ":":
            # Only chart series and projected items share a constructor's
            # name in a pipeline. Named options are followed by an equals sign.
            if previous == "|" and (
                (receiver == "chart" and name == "line")
                or (receiver == "project" and name in ("line", "point", "text"))
            ):
                continue
            receiver = name
        else:
            continue
        if name not in seen:
            seen.append(name)
    return seen


# Reserve the original numbers for examples now grouped into case studies.
# Each entry names the receiving chapter and the labels in publication order.
MOVED_FIGURES = {
    "gaps": ("windows", ("gaps",)),
    "boxes": ("groups", ("boxes",)),
    "histogram": ("groups", ("histogram", "histogram-series")),
    "synt": ("intervals", ("synteny-blocks",)),
}


def figure_id(slug, number, label):
    for original, (chapter, labels) in MOVED_FIGURES.items():
        if slug == chapter and label in labels:
            return f"{original}-{labels.index(label) + 1:02d}"
        if slug == original:
            number += len(labels)
    return f"{slug}-{number:02d}"


def build(src):
    docs = Path(src).resolve()
    if docs.name == "topics":  # Older callers pass the case study directory.
        docs = docs.parent
    pages, problems = [], []
    total = 0
    files = []
    for section in ILLUSTRATED:
        directory = docs / section
        if not directory.is_dir():
            continue
        try:
            files.extend(chapters(directory)[1:])
        except (OSError, ValueError) as error:
            problems.append(str(error))
    for md in files:
        text = md.read_text(encoding="utf-8")
        try:
            blocks = example_blocks(text, require_figures=md.parent.name != "spec")
        except ValueError as error:
            problems.append(f"{md.name}: {error}")
            continue
        figs = [m for m in blocks if m[2] is not None]
        if not figs:
            continue
        slug = md.stem.lower()
        # topics/groups.md already owns the published groups-* links.
        if md.parent.name == "spec" and slug == "groups":
            slug = "scopes"
        if slug in ("all", "examples") or any(p["slug"] == slug for p in pages):
            problems.append(f"Duplicate or reserved gallery slug: {md}")
            continue
        sections = list(headings(text))
        if not sections or sections[0][1] != "#":
            problems.append(f"Missing title in {md}")
            continue
        items = []
        labels = set()
        current = 0
        for i, match in enumerate(figs, 1):
            code, name = match.groups()
            if name in labels:
                problems.append(f"Duplicate figure in {md}: {name}")
                continue
            labels.add(name)
            while current + 1 < len(sections) and sections[current + 1].start() < match.start():
                current += 1
            section = sections[current]
            if section[1] == "#":
                problems.append(f"Missing section for {name} in {md}")
                continue
            body = code.rstrip("\n")
            item = {
                "id": figure_id(slug, i, name),
                "label": name,
                "name": title(section),
                "section": md.relative_to(docs).as_posix() + "#" + anchor(section),
                "code": body,
                "stmts": statements_of(body),
                "lines": len(body.splitlines()),
            }
            try:
                table = figure_table(md, match)
                if table is not None:
                    item["table"] = table.relative_to(docs).as_posix()
                    item["data"] = {"tables": {table.stem: table.read_text(encoding="utf-8")}}
            except (OSError, ValueError) as error:
                problems.append(f"{item['id']} {md.relative_to(docs).as_posix()} ({name}): {error}")
                continue
            items.append(item)
        pages.append({"slug": slug, "title": title(sections[0]), "figs": items})
        total += len(items)
    return pages, total, problems


def examples(docs, pages):
    """Use the directory name as the permanent editor ID, independent of tags."""
    import tomllib

    ids = {fig["id"] for page in pages for fig in page["figs"]}
    slug = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
    drawings = []
    for folder in sorted((docs / "examples").glob("*/")):
        name = folder.name
        if not slug.fullmatch(name) or name in ids:
            raise ValueError(f"Invalid or duplicate example ID: {folder}")
        base = folder / name
        for ext in (".hxs", ".toml", ".png"):
            if not base.with_suffix(ext).is_file():
                raise ValueError(f"Missing example file: {base.with_suffix(ext)}")
        meta = base.with_suffix(".toml")
        try:
            info = tomllib.loads(meta.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as error:
            raise ValueError(f"{meta}: {error}") from error
        fields = {"title", "description", "author", "reference", "license"}
        unknown = info.keys() - fields - {"tags"}
        if unknown:
            raise ValueError(f"{meta}: unknown fields {sorted(unknown)}")
        for key in {"title", "description"} | (info.keys() & fields):
            if not isinstance(info.get(key), str) or not info[key].strip():
                raise ValueError(f"{meta}: expected text for {key}")
        if "reference" in info:
            url = urlsplit(info["reference"])
            if url.scheme != "https" or not url.hostname:
                raise ValueError(f"{meta}: expected an HTTPS reference")
        tags = info.get("tags")
        if (not isinstance(tags, list) or not tags
                or not all(isinstance(t, str) and slug.fullmatch(t) for t in tags)
                or len(set(tags)) != len(tags)):
            raise ValueError(f"{meta}: expected distinct lowercase tags")
        source = base.with_suffix(".hxs")
        item = dict(info, id=name, code=source.read_text(encoding="utf-8"))
        tutorial = docs / "tutorials" / (name + ".md")
        if tutorial.is_file():
            item["section"] = tutorial.relative_to(docs).as_posix()
        tables = {p.stem: p.read_text(encoding="utf-8") for p in example_tables(source)}
        if tables:
            item["data"] = {"tables": tables}
        drawings.append(item)
    return drawings


def data_js(pages, total, drawings):
    data = {
        "generated": "from docs/spec, docs/charts, docs/topics and docs/examples",
        "total": total,
        "pages": pages,
        "examples": drawings,
    }
    body = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    return "window.HELIX_DATA = " + body + ";\n"


def write_js(pages, total, drawings, out):
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    Path(out).write_bytes(data_js(pages, total, drawings).encode("utf-8"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", default=str(ROOT / "docs"))
    ap.add_argument("--out", default=str(ROOT / "target/pages/gallery/data.js"))
    ap.add_argument("--check", action="store_true", help="verify only, write nothing")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()

    if not Path(args.src).is_dir():
        print(f"Missing source directory: {args.src}", file=sys.stderr)
        return 2

    pages, total, problems = build(args.src)

    for p in pages:
        if not args.quiet:
            print(f"{p['slug']:<12} {len(p['figs']):>3} examples  {p['title']}")
    print(f"{'Total':<12} {total:>3} examples")

    if problems:
        for p in problems:
            print(f"Error: {p}", file=sys.stderr)
        return 1

    if not total:
        print("No gallery examples found", file=sys.stderr)
        return 1

    docs = Path(args.src).resolve()
    drawings = examples(docs.parent if docs.name == "topics" else docs, pages)
    print(f"Standalone drawings: {len(drawings)}")
    if args.check:
        target = Path(args.out)
        if not target.is_file():
            print(f"Missing {target}", file=sys.stderr)
            return 1
        if target.read_bytes() != data_js(pages, total, drawings).encode("utf-8"):
            print(
                f"{target} is out of date. Regenerate it with tools/gallery.py.",
                file=sys.stderr,
            )
            return 1
        print("Gallery data is up to date.")
        return 0

    write_js(pages, total, drawings, args.out)
    size = os.path.getsize(args.out)
    print(f"Wrote {args.out} ({size / 1024:.0f} KB)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
