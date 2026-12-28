#!/usr/bin/env python3
"""Read a figure from wherever it lives: a Markdown page, an `.hxs`, or an `.svg`.

Three inputs, one shape out — a name and the SVG text, plus the canvas size the
SVG declares for itself. `preview.py` collects many of them onto one page;
`svg2png.py` turns one into pixels.
"""

from __future__ import annotations

import math
import re
import subprocess
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / "out" / "scratch"

ILLUSTRATED = ("spec", "charts", "topics")

# An illustration consists of a slug and one SVG.
# The `xmlns` is what tells a figure apart from a placeholder shown in prose —
# a section of the rules writes `<svg …>…</svg>` between the same markers to
# explain them, and that must not count as a figure.
FIGURE = re.compile(
    r"<!-- fig (?P<slug>[A-Za-z0-9_-]+) -->\n"
    r'(?P<svg><svg\b[^>]*xmlns="http://www\.w3\.org/2000/svg"[^>]*>.*?</svg>)\n'
    r"<!-- /fig -->",
    re.S,
)

# A fence long enough to hold a shorter one inside it (````text around ```hxs).
# What it holds is an example about examples, not a figure, so it is dropped
# before anything is read.
LONG_FENCE = re.compile(r"^(`{4,})[^\n]*\n.*?^\1[ \t]*$", re.M | re.S)
HXS_FENCE = re.compile(r"^```hxs[ \t]*$", re.M)
FIG_MARK = re.compile(r"<!-- fig ([A-Za-z0-9_-]+) -->")


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def canvas(svg: str) -> tuple[float, float]:
    """Read finite positive dimensions from the SVG root, never its children."""
    try:
        root = ET.fromstring(svg)
    except ET.ParseError as error:
        raise SystemExit(f"SVG 格式错误：{error}") from error
    if root.tag not in ("svg", "{http://www.w3.org/2000/svg}svg"):
        raise SystemExit("根元素不是 SVG")
    try:
        w, h = float(root.get("width", "")), float(root.get("height", ""))
    except ValueError:
        try:
            box = [float(value) for value in re.split(r"[\s,]+", root.get("viewBox", "").strip())]
        except ValueError as error:
            raise SystemExit("SVG 根元素没有有效的 width/height 或 viewBox") from error
        if len(box) != 4 or not all(math.isfinite(value) for value in box):
            raise SystemExit("SVG 的 viewBox 要四个有限数")
        w, h = box[2:]
    if not all(math.isfinite(value) and value > 0 for value in (w, h)):
        raise SystemExit("SVG 的宽高要有限正数")
    return w, h


def hxs_binary() -> Path | None:
    for name in ("hxs.exe", "hxs"):
        for profile in ("debug", "release"):
            candidate = ROOT / "target" / profile / name
            if candidate.exists():
                return candidate
    return None


def compile_hxs(path: Path) -> str:
    """Compile one `.hxs` and read back the SVG. The file itself is scratch."""
    binary = hxs_binary()
    if binary is None:
        raise SystemExit("没有编好的 hxs：先 cargo build")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    svg_path = SCRATCH / (path.stem + ".svg")
    done = subprocess.run(
        [str(binary), str(path), "-o", str(svg_path)],
        capture_output=True,
        text=True,
    )
    if done.returncode != 0:
        sys.stderr.write(done.stdout + done.stderr)
        raise SystemExit(f"{path} 编不过")
    return read(svg_path)


def from_markdown(path: Path) -> list[tuple[str, str]]:
    """Every figure on a Markdown page, in the order it appears.

    A figure belongs to the `hxs` block above it, so the page is read in those
    blocks: everything from one fence to the next, take the first `fig` block in
    it. That is also why a page can show the markers inside a ``text`` fence
    without pretending to be a figure.
    """
    text = LONG_FENCE.sub("", read(path))
    parts = HXS_FENCE.split(text)
    found: list[tuple[str, str]] = []
    for part in parts[1:]:
        m = FIGURE.search(part)
        if m:
            found.append((m.group("slug"), m.group("svg")))
        elif "<!-- fig " in part:
            mark = FIG_MARK.search(part)
            raise SystemExit(
                f"{path}：图 `{mark.group(1) if mark else '?'}` 的标记在，"
                "但中间不是一张 SVG（缺 xmlns？）"
            )
    if not found and "<!-- fig " in text:
        raise SystemExit(f"{path}：有 `<!-- fig … -->`，但没有一个跟在 ```hxs 块后面")
    return found


def as_figure(path: Path) -> list[tuple[str, str]]:
    """Whatever the suffix is, give back (name, SVG) pairs."""
    if path.suffix == ".md":
        return from_markdown(path)
    if path.suffix == ".hxs":
        return [(path.stem, compile_hxs(path))]
    if path.suffix == ".svg":
        return [(path.stem, read(path))]
    raise SystemExit(f"不认识的输入：{path}（要 .md / .hxs / .svg）")


def looks_like_dir(raw: str) -> bool:
    """Does `-o` name a directory, or would it have to be made into one?"""
    return raw.endswith(("/", "\\")) or Path(raw).is_dir()


def names_one_file(raw: str, count: int) -> bool:
    """Is `-o` a path for a single figure rather than a directory to fill?"""
    return count == 1 and not looks_like_dir(raw)


def place(out: str | None, name: str, source: Path, suffix: str, fallback: Path) -> Path:
    """Where one figure's product goes.

    With no `-o`, a figure stays beside its source — the `.hxs` and its `.png`
    are the same figure in two forms — unless the source is a Markdown page, which
    is one file holding many figures, so those gather in `fallback`.
    """
    if out is None:
        base = fallback if source.suffix == ".md" else source.parent
        return base / f"{name}{suffix}"
    if names_one_file(out, 1):
        return Path(out)
    return Path(out) / f"{name}{suffix}"
