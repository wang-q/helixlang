#!/usr/bin/env python3
"""One page, printed by the browser that is already here.

A PNG answers "what does it look like". A PDF answers "give me the drawing": it
is what a paper, a slide deck and a print shop take, and it is where TikZ ends
up. Nothing new is needed to make one — a browser prints to PDF, and a browser
is already what the SVG was written for.

What comes out is the figure at its own size, cropped to the page. One unit is
one pixel is 0.75 pt, so a 640×400 figure becomes a 480×300 pt page with no
margin, which is what `\\includegraphics` wants: no scaling to think about.

Two properties to know before choosing a PDF over a PNG:

- It is vector, and the type travels with it. A Latin label goes in as a subset
  of the face and stays selectable; a Chinese one comes out as Type3 outlines,
  because the browser embeds only TrueType as CID. Both look the same on every
  machine, which is the point; the Chinese one cannot be searched.
- The page size is quantised. Asked for 319.62 px, Chrome hands back 240 pt
  where 239.72 was meant — a third of a point of white at the edge. That is
  invisible to a typesetter and fatal to a pixel test, which is what the PNG
  and `--engine resvg` are for.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

import shot

# `px` in @page is a CSS pixel, which is what the SVG counts in. The print
# engine turns it into points at 96 to the inch, so nothing is rescaled.
PAGE = """<!doctype html>
<meta charset="utf-8">
<style>
@page {{ size: {w}px {h}px; margin: 0 }}
html, body {{ margin: 0; padding: 0 }}
svg {{ display: block }}
</style>
{svg}
"""


def page(svg: str, width: float, height: float) -> str:
    """The figure alone on a page of exactly its size."""
    return PAGE.format(w=width, h=height, svg=svg)


def print_page(html: Path, pdf: Path, exe: str | None = None) -> bool:
    """Print `html` into `pdf`, one page, no header, no footer."""
    exe = shot.find(exe)
    if exe is None:
        sys.stderr.write(shot.NO_BROWSER)
        return False
    pdf.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hxs-export-", dir=pdf.parent) as directory:
        rendered = Path(directory) / "image.pdf"
        try:
            done = subprocess.run(
                [
                    *shot.command(exe, rendered.parent, html),
                    "--headless=new",
                    "--disable-gpu",
                    "--no-pdf-header-footer",
                    "--virtual-time-budget=2000",
                    # Absolute: the browser writes the file from its own working
                    # directory, not from the one this script was started in.
                    f"--print-to-pdf={rendered.resolve()}",
                    html.resolve().as_uri(),
                ],
                capture_output=True,
                text=True,
            )
        except OSError as error:
            sys.stderr.write(f"无法启动渲染程序 {exe}：{error}\n")
            return False
        if done.returncode == 0 and rendered.exists() and rendered.stat().st_size:
            rendered.replace(pdf)
            return True
        tail = "\n".join(
            line for line in (done.stderr or "").splitlines() if "gpu" not in line.lower()
        )
        if tail:
            sys.stderr.write(tail[-800:] + "\n")
        return False
