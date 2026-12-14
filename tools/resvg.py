#!/usr/bin/env python3
"""One PNG, by resvg: no browser, no window, no desktop.

`shot.py` photographs what a reader would see. This renders the same SVG with
the Rust reimplementation of librsvg, which is a library call and so runs where
there is no browser at all — a CI runner, a build box.

The two agree on geometry and disagree on text. resvg walks `font-family` down
a font database and takes the first face it finds; a browser follows the CSS
font-matching rules. On one machine the glyphs land within a pixel of each
other; on two machines they are two different typefaces, so a resvg PNG is
right for a regression test and the browser stays the way to show a figure.

Two things resvg does quietly and this does not:

- No face at all: the words vanish, the exit code stays 0, and one line on
  stderr says `No match for`. A picture of a diagram with the labels missing
  still looks like a diagram, so that line is treated as a failure here.
- A face that exists but is the wrong one: `Fallback from A to B`. The words
  are there and shaped by B, which for a Chinese label on a machine with no
  CJK face means boxes. That is reported and not fatal, because it is the
  normal state of a bare container and the caller may know better.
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
    """An executable that speaks `resvg <svg> <png>`, if there is one."""
    if explicit:
        return explicit
    for name in ("resvg", "resvg.exe"):
        found = shutil.which(name)
        if found:
            return found
    for candidate in (
        Path.home() / ".cargo" / "bin" / "resvg.exe",
        Path.home() / ".cargo" / "bin" / "resvg",
    ):
        if candidate.exists():
            return str(candidate)
    return None


def render(
    svg: Path,
    png: Path,
    width: int,
    height: int,
    exe: str | None = None,
) -> bool:
    """Rasterise `svg` into `png`. Both sides are pixels, given explicitly.

    `--width` and `--height` are passed as whole numbers rather than a zoom
    factor: resvg rounds a fractional canvas up, the browser truncates it, and
    a figure of 319.6 units ends up one pixel wider through one route than the
    other. Naming the size keeps a test comparing two engines from failing over
    a rounding rule.
    """
    exe = find(exe)
    if exe is None:
        sys.stderr.write("没找到 resvg：装一个（cargo install resvg）或换 --engine browser\n")
        return False
    png.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hxs-export-", dir=png.parent) as directory:
        rendered = Path(directory) / "image.png"
        try:
            done = subprocess.run(
                [
                    exe,
                    "--width",
                    str(max(1, width)),
                    "--height",
                    str(max(1, height)),
                    str(svg),
                    str(rendered),
                ],
                capture_output=True,
                text=True,
            )
        except OSError as error:
            sys.stderr.write(f"无法启动渲染程序 {exe}：{error}\n")
            return False
        text = (done.stderr or "") + (done.stdout or "")
        if NO_FACE in text:
            # One line per run of text; the same stack is repeated, so say it once.
            said = sorted({line.strip() for line in text.splitlines() if NO_FACE in line})
            sys.stderr.write("\n".join(said[:4]) + "\n")
            sys.stderr.write(
                "resvg 没找到这些字族，图里的字会整段消失。这一张不算出成："
                "用 --engine browser，或给这台机器装字体。\n"
            )
            return False
        if done.returncode == 0 and rendered.exists() and rendered.stat().st_size:
            notes = sorted({line.strip() for line in text.splitlines() if FALLBACK in line})
            for line in notes[:4]:
                sys.stderr.write(line + "\n")
            rendered.replace(png)
            return True
        if text.strip():
            sys.stderr.write(text.strip()[-800:] + "\n")
        return False
