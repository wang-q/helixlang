#!/usr/bin/env python3
"""One PDF page, written by krilla: no browser, no print dialog.

`paper.py` prints the SVG through a browser, which is the page a reader sees.
This writes the same page straight from the SVG, for places without a browser,
and it writes it exactly: the page is the figure's own size in points, where a
print dialog snaps the canvas to a grid of its own.

The picture is the one resvg would draw — same parser, same font database — so
what changes between the two routes is the container, not the geometry. What
changes against the browser:

- Chinese stays selectable. A browser cannot subset a CJK face into the PDF
  text machinery and writes the glyphs as Type3 outlines instead; this embeds
  the face as a CID font, so the words can be found and copied.
- The page is not quantised. 190.99 units is 143.24 pt here; the browser came
  back with 143.04.
- A page whose labels could not be set is a failure, not a blank. `usvg` names
  the family it could not find and the binary exits 3.

    python tools/svg2pdf.py figures/tree.svg -o out.pdf --engine krilla

Needs `tools/svg-pdf` built once:

    cargo build --manifest-path tools/svg-pdf/Cargo.toml
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

NO_FACE = "No match for"
FALLBACK = "Fallback from"


def find(explicit: str | None = None) -> str | None:
    """An executable that speaks `svgpdf <svg> <pdf>`, if there is one."""
    if explicit:
        return explicit
    for name in ("svgpdf", "svgpdf.exe"):
        found = shutil.which(name)
        if found:
            return found
    for profile in ("release", "debug"):
        candidate = Path(__file__).resolve().parent / ".." / "target" / profile
        for name in ("svgpdf.exe", "svgpdf"):
            if (candidate / name).exists():
                return str(candidate / name)
    return None


def render(svg: str | Path, pdf: Path, exe: str | None = None) -> bool:
    """Write `svg` to `pdf`, one page, the size of the figure."""
    exe = find(exe)
    if exe is None:
        sys.stderr.write(
            "没有编好的 svgpdf：cargo build --manifest-path "
            "tools/svg-pdf/Cargo.toml，或用 --engine browser\n"
        )
        return False
    pdf.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hxs-export-", dir=pdf.parent) as directory:
        rendered = Path(directory) / "image.pdf"
        try:
            done = subprocess.run(
                [exe, str(svg), str(rendered)],
                capture_output=True,
                text=True,
            )
        except OSError as error:
            sys.stderr.write(f"无法启动渲染程序 {exe}：{error}\n")
            return False
        text = (done.stderr or "") + (done.stdout or "")
        if done.returncode == 3 or NO_FACE in text:
            # One line per run of text; the same stack repeats, so say it once.
            said = sorted({line.strip() for line in text.splitlines() if NO_FACE in line})
            sys.stderr.write("\n".join(said[:4]) + "\n")
            return False
        if done.returncode == 0 and rendered.exists() and rendered.stat().st_size:
            for line in sorted({line.strip() for line in text.splitlines() if FALLBACK in line}):
                sys.stderr.write(line + "\n")
            rendered.replace(pdf)
            return True
        if text.strip():
            sys.stderr.write(text.strip()[-800:] + "\n")
        return False
