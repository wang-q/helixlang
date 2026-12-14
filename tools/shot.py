#!/usr/bin/env python3
"""One screenshot, by the browser that is already on the machine.

There is no rasteriser in the crate: the SVG is the artifact, and what turns it
into pixels is whatever is going to show it. In practice that is a browser, so
this asks a headless Edge, Chrome or Chromium to render the file and photograph
the window.
No extra install, and the PNG is what a reader would actually see.

The window must be exactly the canvas: a browser lays an SVG out as a document,
so a wider window leaves a margin and a narrower one crops.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from pathlib import Path

BROWSERS = [
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
    "/usr/bin/google-chrome",
]


def find(explicit: str | None = None) -> str | None:
    """An executable that speaks `--headless=new --screenshot`."""
    if explicit:
        return explicit
    for name in ("msedge", "chrome", "chromium", "google-chrome"):
        found = shutil.which(name)
        if found:
            return found
    for candidate in BROWSERS:
        if Path(candidate).exists():
            return candidate
    return None


def capture(
    target: Path,
    png: Path,
    width: int,
    height: int,
    scale: float = 2.0,
    exe: str | None = None,
) -> bool:
    """Render `target` (an .svg or .html) into `png`, `scale` pixels per unit."""
    exe = find(exe)
    if exe is None:
        sys.stderr.write("没找到浏览器：用 --browser 指定 chrome / msedge 的路径\n")
        return False
    png.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hxs-shot-", dir=png.parent) as directory:
        rendered = Path(directory) / "image.png"
        try:
            done = subprocess.run(
                [
                    exe,
                    "--headless=new",
                    "--disable-gpu",
                    "--hide-scrollbars",
                    f"--force-device-scale-factor={scale:g}",
                    "--virtual-time-budget=2000",
                    f"--window-size={width},{height}",
                    # Absolute: the browser writes the file from its own working
                    # directory, not from the one this script was started in.
                    f"--screenshot={rendered.resolve()}",
                    target.resolve().as_uri(),
                ],
                capture_output=True,
                text=True,
            )
        except OSError as error:
            sys.stderr.write(f"无法启动渲染程序 {exe}：{error}\n")
            return False
        if done.returncode == 0 and rendered.exists() and rendered.stat().st_size:
            rendered.replace(png)
            return True
    # Edge sometimes refuses a profile it cannot write and says so only on
    # stderr; show that instead of a bare "failed".
    tail = "\n".join(
        line for line in (done.stderr or "").splitlines() if "gpu" not in line.lower()
    )
    if tail:
        sys.stderr.write(tail[-800:] + "\n")
    return False
