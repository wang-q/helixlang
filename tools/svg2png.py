#!/usr/bin/env python3
"""Turn a figure into PNG — the thing a slide, a chat window, or a paper wants.

`hxs` writes SVG, and SVG is the artifact. A PNG is a rasterisation of it, which
is a different job: there is no rasteriser in the crate, and adding one would
mean a new dependency for a file that is always a copy of something else. A
headless browser is already on the machine and is what the SVG was written for,
so it does the job — at 2× by default, because a figure in a document is usually
read on something with more pixels than a 96-dpi screen.

    python tools/svg2png.py figures/tree.hxs             # → figures/tree.png
    python tools/svg2png.py figures/tree.svg -o out.png
    python tools/svg2png.py a.hxs b.svg -o out/          # → out/a.png, out/b.png
    python tools/svg2png.py docs/topics/coordinates.md -o out/cards/

`--engine resvg` swaps the browser for resvg, for places without one. It is not
the better picture: see `resvg.py` for what changes, and for why a rendering
that loses every label is reported as a failure.
"""

from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import figures
import resvg
import shot

PNG_FALLBACK = figures.ROOT / "out" / "png"


def main() -> int:
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("inputs", nargs="+", help=".hxs / .svg / .md")
    parser.add_argument(
        "-o",
        "--output",
        help="a .png path, or a directory (trailing slash, or one that exists)",
    )
    parser.add_argument("--scale", type=float, default=2.0, help="pixels per unit (default 2)")
    parser.add_argument(
        "--engine",
        choices=("browser", "resvg"),
        default="browser",
        help="what rasterises the SVG (default browser: it is what the reader sees)",
    )
    parser.add_argument("--browser", help="browser executable, if it is not found")
    parser.add_argument("--resvg", help="resvg executable, if it is not found")
    args = parser.parse_args()
    if not math.isfinite(args.scale) or args.scale <= 0:
        parser.error("--scale 要一个有限正数")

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
        target = figures.place(args.output, name, source, ".png", PNG_FALLBACK).resolve()
        if target in sources:
            raise SystemExit(f"输出路径会覆盖输入：{target}")
        if target in targets:
            raise SystemExit(f"多个图的输出路径重复：{target}")
        targets.add(target)

    if args.engine == "browser":
        exe = shot.find(args.browser)
        if exe is None:
            sys.stderr.write("没找到浏览器：用 --browser 指定 chrome / msedge 的路径\n")
            return 1
    else:
        exe = resvg.find(args.resvg)
        if exe is None:
            sys.stderr.write("没找到 resvg：cargo install resvg，或用 --resvg 指定路径\n")
            return 1

    failed = 0
    for name, svg, source in jobs:
        target = figures.place(args.output, name, source, ".png", PNG_FALLBACK)

        w, h = figures.canvas(svg)
        px, py = max(1, round(w * args.scale)), max(1, round(h * args.scale))
        # The renderers read from a file, so the SVG has to exist somewhere.
        svg_path = figures.SCRATCH / f"{name}.svg"
        svg_path.parent.mkdir(parents=True, exist_ok=True)
        svg_path.write_text(svg, encoding="utf-8", newline="\n")

        if args.engine == "resvg":
            done = resvg.render(svg_path, target, px, py, exe)
        else:
            done = shot.capture(svg_path, target, int(w), int(h), args.scale, exe)
        if done:
            dimensions = (
                f"{px}×{py}" if args.engine == "resvg"
                else f"视口 {int(w)}×{int(h)} @{args.scale:g}x"
            )
            print(f"{name} → {target}  ({dimensions})")
        else:
            sys.stderr.write(f"{name}：没出 PNG\n")
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
