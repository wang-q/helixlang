#!/usr/bin/env python3
"""Extract each code block and its figure from docs/topics/*.md into data.js.

The Markdown stays the source of truth: topic page figures are byte-locked by
tests/topics.rs. README.md is a rule page whose example SVG is a placeholder;
the Rust test compiles it separately. Nothing is compiled here, so
this script runs on a machine with no Rust toolchain.

    $ python docs/gallery/tools/gallery.py --src docs/topics
    $ python docs/gallery/tools/gallery.py --src /path/to/helixlang-main/docs/topics --check
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path

FENCE = re.compile(r"```hxs\r?\n(.*?)```", re.S)
FIG = re.compile(r"<!-- fig ([\w.-]+) -->\r?\n(.*?)<!-- /fig -->", re.S)
H1 = re.compile(r"^#\s+(.+?)\s*$", re.M)
SCRIPT = re.compile(r"<script\b.*?</script>", re.S)

# Learning order first; the rest alphabetical. A page not listed goes last.
ORDER = ["coordinates", "paths", "nodes", "arrows", "data", "intervals", "synt", "windows", "gaps", "groups", "boxes", "histogram", "composition", "chart", "tree", "projection"]

DIRECTIVES = set("draw style layer spacing bbox trim clip pic each".split())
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
        if name == "options" and after == "(" and receiver is None:
            receiver = name
        if name == "as":
            if loop:
                loop = False
                continue
        elif name in DIRECTIVES and previous in (";", "{", "}"):
            if after == "=>" or (name == "trim" and after == "("):
                continue
            loop = name == "each"
        elif name in CONSTRUCTORS and after == "(":
            # A chart series, projected object or node label can share
            # a name with a constructor in a pipeline.
            if previous == "|" and (
                (receiver in ("chart", "project", "options") and name in ("grid", "line", "point", "text"))
                or (receiver in ("rect", "circle", "ellipse") and name in ("text", "math"))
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


def build(src):
    pages, problems = [], []
    total = 0
    for md in sorted(Path(src).glob("*.md"), key=lambda p: slug_order(p.stem.lower())):
        if md.name == "README.md":
            continue
        text = md.read_text(encoding="utf-8")
        codes = FENCE.findall(text)
        figs = FIG.findall(text)
        if len(codes) != len(figs) or not (
            text.count("<!-- fig ") == len(figs) == text.count("<!-- /fig -->")
        ):
            problems.append(
                f"{md.name}: check figure markers, {len(codes)} hxs blocks vs {len(figs)} figures"
            )
            continue
        page_data = None
        sidecar = md.with_suffix(".tsv")
        if sidecar.is_file():
            page_data = {"tables": {md.stem: sidecar.read_text(encoding="utf-8")}}
        items = []
        for i, ((name, svg), code) in enumerate(zip(figs, codes), 1):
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
            if page_data is not None:
                item["data"] = page_data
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
        "generated": "from docs/topics/*.md",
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
                f"{target} 与 docs/topics 不同步：重跑 tools/gallery.py 写回",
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
