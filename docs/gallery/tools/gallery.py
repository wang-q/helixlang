#!/usr/bin/env python3
"""Extract illustrated examples from docs/topics and docs/spec into data.js.

Every topic example has a figure. Specification chapters may also have
standalone examples. Only code followed by a named figure enters the gallery.
tests/topics.rs checks the SVGs and compiles the placeholder in topics/README.md
separately. This script needs no Rust toolchain.

    $ python docs/gallery/tools/gallery.py --src docs/topics
    $ python docs/gallery/tools/gallery.py --src /path/to/helixlang-main/docs/topics --check
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path

EXAMPLE = re.compile(
    r"```hxs\r?\n(.*?)```(?:\s*<!-- fig ([\w.-]+) -->\r?\n(.*?)<!-- /fig -->)?", re.S
)
H1 = re.compile(r"^#\s+(.+?)\s*$", re.M)
SCRIPT = re.compile(r"<script\b.*?</script>", re.S)

# Learning order first; the rest alphabetical. A page not listed goes last.
ORDER = ["coordinates", "paths", "nodes", "arrows", "data", "intervals", "synt", "windows", "gaps", "groups", "boxes", "histogram", "bar", "line", "area", "scatter", "heatmap", "pie", "radar", "parallel", "stages", "micro", "stocks", "vectors", "contours", "sets", "flows", "forest", "paired", "swarm", "ridges", "volcano", "manhattan", "quantiles", "matrix", "regression", "loess", "diagnostics", "joint", "hexbin", "raincloud", "agreement", "survival", "panels", "composition", "chart", "tree", "projection"]

DIRECTIVES = set("import draw each layer page".split())
CONSTRUCTORS = set(
    """line curve spline bend parabola brace row arc wedge rect circle ellipse grid
       text math point meet tree chart group edges paths svg boolean project usepic""".split()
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
    for previous, name, after in zip([";"] + words, words, words[1:] + [""]):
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


def title_of(text, fallback):
    m = H1.search(text)
    if not m:
        return fallback
    title = m.group(1).strip()
    return title if len(title) <= 24 else title[:24] + "…"


def slug_order(slug):
    return (ORDER.index(slug) if slug in ORDER else len(ORDER), slug)


def example_blocks(text, *, require_figures):
    """Match each block with its own optional figure, keeping the source offset."""
    blocks = list(EXAMPLE.finditer(text))
    count = sum(m[2] is not None for m in blocks)
    if (require_figures and count != len(blocks)) or not (
        text.count("<!-- fig ") == count == text.count("<!-- /fig -->")
    ):
        raise ValueError(f"check figure markers, {len(blocks)} hxs blocks and {count} paired figures")
    return blocks


def figure_data(md, match):
    """Use the table named directly above this block, or the optional page TSV."""
    text, end = match.string, match.start()
    start = text.rfind("\n", 0, max(0, end - 1)) + 1
    marker = text[start:end].strip()
    if marker.startswith("<!-- data"):
        name = r"[A-Za-z_][A-Za-z_0-9]*"
        table = re.fullmatch(rf"<!-- data (?:({name})/)?({name}) -->", marker)
        if not table:
            raise ValueError(f"invalid table marker: {marker}")
        sidecar = md.parent / (table[1] or md.stem) / f"{table[2]}.tsv"
    else:
        sidecar = md.with_suffix(".tsv")
        if not sidecar.is_file():
            return None
    return {"tables": {sidecar.stem: sidecar.read_text(encoding="utf-8")}}


def build(src):
    topics = Path(src).resolve()
    files = [*topics.glob("*.md"), *(topics.parent / "spec").glob("*.md")]
    pages, problems = [], []
    total = 0
    for md in sorted(files, key=lambda p: slug_order(p.stem.lower())):
        if md.name == "README.md":
            continue
        text = md.read_text(encoding="utf-8")
        try:
            blocks = example_blocks(text, require_figures=md.parent == topics)
        except ValueError as error:
            problems.append(f"{md.name}: {error}")
            continue
        figs = [m for m in blocks if m[2] is not None]
        if not figs:
            continue
        items = []
        for i, match in enumerate(figs, 1):
            code, name, svg = match.groups()
            svg = SCRIPT.sub("", svg).strip()
            body = code.rstrip("\n")
            item = {
                "id": f"{md.stem}-{i:02d}",
                "label": name,
                "code": body,
                "svg": svg,
                "stmts": statements_of(body),
                "lines": len(body.splitlines()),
            }
            try:
                data = figure_data(md, match)
            except (OSError, ValueError) as error:
                problems.append(f"{md.name} ({name}): {error}")
                continue
            if data is not None:
                item["data"] = data
            items.append(item)
        pages.append(
            {
                "slug": md.stem.lower(),
                "title": title_of(text, md.stem),
                "figs": items,
            }
        )
        total += len(items)
    return pages, total, problems


def data_js(pages, total):
    data = {
        "generated": "from docs/topics and docs/spec",
        "total": total,
        "pages": pages,
    }
    body = json.dumps(data, ensure_ascii=False, separators=(",", ":"))
    return "window.HELIX_DATA = " + body + ";\n"


def write_js(pages, total, out):
    Path(out).write_bytes(data_js(pages, total).encode("utf-8"))


def main():
    here = Path(__file__).resolve().parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", default=str(here / "../../topics"))
    ap.add_argument("--out", default=str(here / "../data.js"))
    ap.add_argument("--check", action="store_true", help="verify only, write nothing")
    ap.add_argument("--quiet", action="store_true")
    args = ap.parse_args()

    if not Path(args.src).is_dir():
        print(f"找不到源目录：{args.src}", file=sys.stderr)
        return 2

    pages, total, problems = build(args.src)

    for p in pages:
        if not args.quiet:
            print(f"{p['slug']:<12} {len(p['figs']):>3} 组  {p['title']}")
    print(f"{'合计':<12} {total:>3} 组")

    if problems:
        for p in problems:
            print(f"错：{p}", file=sys.stderr)
        return 1

    if not total:
        print("No gallery examples found", file=sys.stderr)
        return 1

    if args.check:
        target = Path(args.out)
        if not target.is_file():
            print(f"缺少 {target}", file=sys.stderr)
            return 1
        if target.read_bytes() != data_js(pages, total).encode("utf-8"):
            print(
                f"{target} is out of date. Regenerate it with docs/gallery/tools/gallery.py.",
                file=sys.stderr,
            )
            return 1
        print("校验通过，未写文件")
        return 0

    write_js(pages, total, args.out)
    size = os.path.getsize(args.out)
    print(f"已写 {args.out}（{size / 1024:.0f} KB）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
