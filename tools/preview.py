#!/usr/bin/env python3
"""Lay figures out on one page, so a whole topic can be checked at a glance.

A topic page keeps a dozen small SVGs inline, each under the code that drew it.
Reading them one by one means scrolling and squinting; reading them together
means you can see that one diagram is unbalanced, that two of them disagree
about where a dot goes, or that a card is empty. This puts them side by side.

    python tools/preview.py                        # every figure on every topic page
    python tools/preview.py --page coordinates     # one page
    python tools/preview.py --only foot,distance    # a few figures, by slug
    python tools/preview.py --png                  # also screenshot it
    python tools/preview.py figures/primer.hxs --png

The page it writes is scratch: `out/preview/index.html` (and `.png`). Nothing
under `docs/` is touched — the figures there are the source of truth, and
`tests/topics.rs` is what keeps them honest. For one figure as a deliverable
PNG, `tools/svg2png.py` is the tool.
"""

from __future__ import annotations

import argparse
import math
import html
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import figures
import shot

OUT = figures.ROOT / "out" / "preview"

STYLE = """\
:root { color-scheme: light; }
body { margin: 0; background: #eef1f4; padding: 14px;
       font: 13px/1.5 system-ui, "Segoe UI", sans-serif; color: #333; }
.grid { display: grid; gap: 12px; }
.card { background: #fff; border: 1px solid #d6dde5; border-radius: 8px;
        padding: 8px; overflow: hidden; }
.tag { color: #667; margin: 0 0 6px; font-variant-numeric: tabular-nums; }
svg { display: block; margin: 0 auto; max-width: 100%; height: auto; }
"""


def collect(args: argparse.Namespace) -> list[tuple[str, str]]:
    cards: list[tuple[str, str]] = []
    if args.inputs:
        for raw in args.inputs:
            for slug, svg in figures.as_figure(Path(raw)):
                cards.append((f"{Path(raw).stem}/{slug}", svg))
    else:
        docs = figures.ROOT / "docs"
        pages = [*(docs / "topics").glob("*.md"), *(docs / "spec").glob("*.md")]
        if args.page:
            wanted = {args.page.removesuffix(".md")}
            pages = [p for p in pages if p.stem in wanted]
            if not pages:
                raise SystemExit(f"没有叫 {args.page} 的题目页")
        for path in sorted(pages, key=lambda p: p.stem):
            if path.name == "README.md":
                continue
            for slug, svg in figures.from_markdown(path):
                cards.append((f"{path.stem}/{slug}", svg))
    if args.only:
        keep = {s.strip() for s in args.only.split(",") if s.strip()}
        cards = [(s, v) for s, v in cards if s.rsplit("/", 1)[-1] in keep]
    if not cards:
        raise SystemExit("一张图都没有")
    return cards


def page(cards: list[tuple[str, str]], cols: int, title: str) -> str:
    cells = "\n".join(
        f'<div class="card"><p class="tag">{html.escape(slug)}</p>\n{svg}\n</div>'
        for slug, svg in cards
    )
    return (
        "<!doctype html>\n<meta charset=utf-8>\n"
        f"<title>{html.escape(title)}</title>\n"
        f"<style>\n{STYLE}</style>\n"
        f'<div class="grid" style="grid-template-columns:repeat({cols},1fr)">\n'
        f"{cells}\n</div>\n"
    )


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("inputs", nargs="*", help=".md / .hxs / .svg; default: figures in docs/topics and docs/spec")
    parser.add_argument("--page", help="with no inputs, one topic page by stem")
    parser.add_argument("--only", help="comma-separated slugs to keep")
    parser.add_argument("--cols", type=int, default=3, help="columns (default 3)")
    parser.add_argument("--png", action="store_true", help="screenshot the page")
    parser.add_argument("--width", type=int, default=0, help="screenshot width; default by columns")
    parser.add_argument("--height", type=int, default=0, help="screenshot height; default estimated")
    parser.add_argument("--scale", type=float, default=2.0, help="device scale factor (default 2)")
    parser.add_argument("--browser", help="browser executable, if it is not found")
    parser.add_argument("--title", default="figures")
    args = parser.parse_args()
    if not math.isfinite(args.scale) or args.scale <= 0:
        parser.error("--scale 要一个有限正数")

    cards = collect(args)
    # Three columns of one figure is a page three times as wide as it needs.
    cols = max(1, min(args.cols, len(cards)))
    OUT.mkdir(parents=True, exist_ok=True)
    html_path = OUT / "index.html"
    html_path.write_text(page(cards, cols, args.title), encoding="utf-8", newline="\n")
    print(f"{len(cards)} 张图 → {html_path.relative_to(figures.ROOT)}")

    if not args.png:
        return 0

    # The widest figure decides how wide a card may be; a card that is narrower
    # than its figure would scale it down and hide misalignments at 1:1.
    widest = max(figures.canvas(svg)[0] for _, svg in cards)
    tallest = max(figures.canvas(svg)[1] for _, svg in cards)
    card = int(widest) + 18
    width = args.width or cols * card + (cols - 1) * 12 + 28
    rows = (len(cards) + cols - 1) // cols
    height = args.height or rows * (int(tallest) + 40) + (rows - 1) * 12 + 28

    png_path = OUT / "index.png"
    if not shot.capture(html_path, png_path, width, height, args.scale, args.browser):
        sys.stderr.write(f"截图没出来：{png_path}\n")
        return 1
    print(f"{width}×{height} @{args.scale:g}x → {png_path.relative_to(figures.ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
