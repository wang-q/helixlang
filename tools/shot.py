#!/usr/bin/env python3
"""One screenshot, by the browser that is already on the machine.

Use this for browser previews of SVG files. The hxs CLI can also render
PNG directly from source without a browser.

The window must be exactly the canvas: a browser lays an SVG out as a document,
so a wider window leaves a margin and a narrower one crops.
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from pathlib import Path

NO_BROWSER = "No supported Chrome, Edge or Chromium found. Use --browser to specify an executable.\n"
FLATPAK_EDGE = "com.microsoft.Edge"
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
    """Return a native executable or the Flatpak Edge application ID."""
    if explicit:
        return explicit
    for name in ("msedge", "microsoft-edge", "microsoft-edge-stable", "chrome", "chromium", "google-chrome"):
        found = shutil.which(name)
        if found:
            return found
    for candidate in BROWSERS:
        if Path(candidate).exists():
            return candidate
    if sys.platform == "linux" and shutil.which("flatpak"):
        if subprocess.run(["flatpak", "info", FLATPAK_EDGE], capture_output=True).returncode == 0:
            return FLATPAK_EDGE
    return None


def command(exe: str, directory: Path, source: Path | None = None) -> list[str]:
    """Expose only the input and the per-run scratch directory to Flatpak."""
    if exe != FLATPAK_EDGE:
        return [exe]
    scratch = Path(directory).resolve()
    args = ["flatpak", "run", f"--filesystem={scratch}"]
    if source is not None:
        args.append(f"--filesystem={source.resolve()}:ro")
    args.append(FLATPAK_EDGE)
    if source is not None:
        args.append(f"--user-data-dir={scratch / 'profile'}")
    return args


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
        sys.stderr.write(NO_BROWSER)
        return False
    png.parent.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(prefix="hxs-shot-", dir=png.parent) as directory:
        rendered = Path(directory) / "image.png"
        try:
            done = subprocess.run(
                [
                    *command(exe, rendered.parent, target),
                    "--headless=new",
                    "--disable-gpu",
                    "--hide-scrollbars",
                    # Preserve the SVG's alpha instead of compositing it on browser white.
                    *(["--default-background-color=00000000"] if target.suffix == ".svg" else []),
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
