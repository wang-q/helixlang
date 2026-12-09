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
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import figures
import shot

PNG_FALLBACK = figures.ROOT / "out" / "png"


def looks_like_dir(raw: str) -> bool:
    return raw.endswith(("/", "\\"))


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
    parser.add_argument("--browser", help="browser executable, if it is not found")
    args = parser.parse_args()

    jobs: list[tuple[str, str, Path]] = []
    for raw in args.inputs:
        path = Path(raw)
        for name, svg in figures.as_figure(path):
            jobs.append((name, svg, path))

    out = Path(args.output) if args.output else None
    if out is not None and len(jobs) > 1 and not (looks_like_dir(args.output) or out.is_dir()):
        raise SystemExit(f"{len(jobs)} 张图不能写进一个文件：`-o` 给一个目录")

    exe = shot.find(args.browser)
    if exe is None:
        sys.stderr.write("没找到浏览器：用 --browser 指定 chrome / msedge 的路径\n")
        return 1

    failed = 0
    for name, svg, source in jobs:
        if out is None:
            base = PNG_FALLBACK if source.suffix == ".md" else source.parent
            target = base / f"{name}.png"
        elif len(jobs) == 1 and not (looks_like_dir(args.output) or out.is_dir()):
            target = out
        else:
            target = out / f"{name}.png"

        w, h = figures.canvas(svg)
        # The browser renders from a file, so the SVG has to exist somewhere.
        svg_path = figures.SCRATCH / f"{name}.svg"
        svg_path.parent.mkdir(parents=True, exist_ok=True)
        svg_path.write_text(svg, encoding="utf-8", newline="\n")

        if shot.capture(svg_path, target, int(w), int(h), args.scale, exe):
            px = f"{int(round(w * args.scale))}×{int(round(h * args.scale))}"
            print(f"{name} → {target}  ({px})")
        else:
            sys.stderr.write(f"{name}：没出 PNG\n")
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
