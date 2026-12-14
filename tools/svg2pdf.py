#!/usr/bin/env python3
"""Turn a figure into PDF — the thing a paper, a deck, or a print shop wants.

The SVG is the artifact and this is a container for it: a page the size of the
figure, no margin, vector throughout, the type carried along. A browser prints
to PDF and a browser is already here, so that is the default route.

    python tools/svg2pdf.py figures/tree.hxs             # → figures/tree.pdf
    python tools/svg2pdf.py figures/tree.svg -o out.pdf
    python tools/svg2pdf.py a.hxs b.svg -o out/          # → out/a.pdf, out/b.pdf
    python tools/svg2pdf.py docs/topics/coordinates.md -o out/cards/

`--engine krilla` writes the page without a browser, which is the route for a
CI runner or a container. It also keeps the page size exact and the Chinese
selectable; see `svgpdf.py` for what else changes, and for the one build step it
needs before the first run.

One figure, one page; several figures, several files, as with `svg2png.py`.
Putting them on one sheet is a typesetting job, and `preview.py`'s page is the
thing to print when the sheet is what you want.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import figures
import paper
import shot
import svgpdf

PDF_FALLBACK = figures.ROOT / "out" / "pdf"


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("inputs", nargs="+", help=".hxs / .svg / .md")
    parser.add_argument(
        "-o",
        "--output",
        help="a .pdf path, or a directory (trailing slash, or one that exists)",
    )
    parser.add_argument("--browser", help="browser executable, if it is not found")
    parser.add_argument(
        "--engine",
        choices=("browser", "krilla"),
        default="browser",
        help="what prints the page (default browser: it is what the reader sees)",
    )
    parser.add_argument("--krilla", help="svgpdf executable, if it is not found")
    args = parser.parse_args()

    jobs: list[tuple[str, str, Path]] = []
    for raw in args.inputs:
        path = Path(raw)
        for name, svg in figures.as_figure(path):
            jobs.append((name, svg, path))

    if args.output and len(jobs) > 1 and not figures.looks_like_dir(args.output):
        raise SystemExit(f"{len(jobs)} 张图不能写进一个文件：`-o` 给一个目录")

    sources = {Path(raw).resolve() for raw in args.inputs}
    targets: set[Path] = set()
    for name, _, source in jobs:
        target = figures.place(args.output, name, source, ".pdf", PDF_FALLBACK).resolve()
        if target in sources:
            raise SystemExit(f"输出路径会覆盖输入：{target}")
        if target in targets:
            raise SystemExit(f"多个图的输出路径重复：{target}")
        targets.add(target)

    exe = shot.find(args.browser) if args.engine == "browser" else svgpdf.find(args.krilla)
    if exe is None:
        if args.engine == "browser":
            sys.stderr.write("没找到浏览器：用 --browser 指定 chrome / msedge 的路径\n")
        else:
            sys.stderr.write(
                "没找到 svgpdf：cargo build --manifest-path "
                "tools/svg-pdf/Cargo.toml，或用 --krilla 指定路径\n"
            )
        return 1

    failed = 0
    for name, svg, source in jobs:
        target = figures.place(args.output, name, source, ".pdf", PDF_FALLBACK)
        w, h = figures.canvas(svg)
        # The renderers read from a file, so the SVG has to exist somewhere.
        svg_path = figures.SCRATCH / f"{name}.svg"
        svg_path.parent.mkdir(parents=True, exist_ok=True)
        svg_path.write_text(svg, encoding="utf-8", newline="\n")
        if args.engine == "browser":
            html_path = figures.SCRATCH / f"{name}.print.html"
            html_path.parent.mkdir(parents=True, exist_ok=True)
            html_path.write_text(paper.page(svg, w, h), encoding="utf-8", newline="\n")
            done = paper.print_page(html_path, target, exe)
        else:
            done = svgpdf.render(svg_path, target, exe)

        if done:
            print(f"{name} → {target}  ({w * 0.75:.2f}×{h * 0.75:.2f} pt)")
        else:
            sys.stderr.write(f"{name}：没出 PDF\n")
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
