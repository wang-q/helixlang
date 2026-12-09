#!/usr/bin/env python3
"""The reference manual's own pages, as pixels.

A figure is drawn here because a page in `ref/` says something, and the `.tex`
only says what was written — not what came out. Page 147 prints the same three
squares twice, once for `++` and once for `+`, because the difference lives in
the prose and no picture shows it; the projection example on page 152 puts all
three feet inside their sides and so never shows the case its own text allows.
Reading the source is not reading the picture.

    python tools/manual.py 147                  # → out/scratch/manual-p147.png
    python tools/manual.py 147 --panels         # each example panel, cropped
    python tools/manual.py --find "previous position"   # which page says that

Needs `pymupdf` (`python -m pip install pymupdf`).
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import figures

PDF = figures.ROOT / "ref" / "pgf_3.1.12.tds" / "pgf" / "pgfmanual.pdf"

# The example panels are the pale yellow rectangles the manual puts an example's
# picture in. Everything else on the page is white paper, black ink or one of
# the beamer block colours, and none of those is this yellow.
def panels(page) -> list:
    out = []
    for d in page.get_drawings():
        fill = d.get("fill")
        if not fill:
            continue
        r, g, b = fill[:3]
        if r > 0.9 and g > 0.9 and 0.7 < b < 0.97:
            w = d["rect"].width
            h = d["rect"].height
            if 15 < w < 140 and 15 < h < 140:
                out.append(d["rect"])
    return sorted(out, key=lambda r: (r.y0, r.x0))


def find(doc, text: str) -> int:
    """Print the pages whose text holds `text`, with the line it landed on."""
    hits = 0
    for i, page in enumerate(doc, 1):
        body = page.get_text()
        if text in body:
            hits += 1
            line = next(l for l in body.splitlines() if text in l)
            print(f"{i}: {line.strip()[:100]}")
    if not hits:
        sys.stderr.write(f"没有一页讲“{text}”\n")
    return hits


def main() -> int:
    parser = argparse.ArgumentParser(
        description="把 ref/ 里的手册页渲成 PNG，好让画出来的图对着原图核。"
    )
    parser.add_argument("page", nargs="*", type=int, help="页号，从 1 起")
    parser.add_argument("--pdf", default=str(PDF), help="换一本手册")
    parser.add_argument("--dpi", type=int, default=170, help="整页渲染的清晰度")
    parser.add_argument(
        "--panels", action="store_true", help="每个示例面板各裁一张（600 dpi）"
    )
    parser.add_argument("--find", help="找讲这句话的页，不出图")
    args = parser.parse_args()

    try:
        import pymupdf
    except ImportError:
        sys.stderr.write("缺 pymupdf：python -m pip install pymupdf\n")
        return 1

    path = Path(args.pdf)
    if not path.exists():
        sys.stderr.write(f"没有这本手册：{path}\n")
        return 1
    doc = pymupdf.open(str(path))
    figures.SCRATCH.mkdir(parents=True, exist_ok=True)

    if args.find:
        return 0 if find(doc, args.find) else 1
    if not args.page:
        parser.error("给一个页号，或者用 --find")

    for number in args.page:
        if not 1 <= number <= doc.page_count:
            sys.stderr.write(f"第 {number} 页不存在：这本 {doc.page_count} 页\n")
            return 1
        page = doc[number - 1]
        if args.panels:
            found = panels(page)
            if not found:
                sys.stderr.write(f"第 {number} 页没有示例面板\n")
            for i, rect in enumerate(found, 1):
                pix = page.get_pixmap(dpi=600, clip=rect)
                out = figures.SCRATCH / f"manual-p{number}-{i}.png"
                pix.save(str(out))
                print(f"{out}  {pix.width}×{pix.height}")
        else:
            pix = page.get_pixmap(dpi=args.dpi)
            out = figures.SCRATCH / f"manual-p{number}.png"
            pix.save(str(out))
            print(f"{out}  {pix.width}×{pix.height}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
