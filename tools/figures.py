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
import tempfile
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / "out" / "scratch"

ILLUSTRATED = ("spec", "charts", "topics")

# A fence long enough to hold a shorter one inside it (````text around ```hxs).
# What it holds is an example about examples, not a figure, so it is dropped
# before anything is read.
LONG_FENCE = re.compile(r"^(`{4,})[^\n]*\n.*?^\1[ \t]*$", re.M | re.S)
EXAMPLE = re.compile(
    r"^```hxs[ \t]*\r?\n(.*?)^```[ \t]*\r?$"
    r"(?:\n(?:[ \t]*\r?\n)*<!-- fig ([A-Za-z0-9_.-]+) -->[ \t]*\r?$)?", re.M | re.S
)


def example_blocks(text, *, require_figures):
    """Pair each named marker with the preceding block, keeping source offsets."""
    text = LONG_FENCE.sub(lambda quote: " " * len(quote[0]), text)
    blocks = list(EXAMPLE.finditer(text))
    count = sum(m[2] is not None for m in blocks)
    prose = EXAMPLE.sub("", text)
    if (require_figures and count != len(blocks)) or re.search(
        r"^[ \t]*(?:<!-- /?fig\b|<svg\b|```hxs[ \t]*\r?$)", prose, re.M
    ):
        raise ValueError(f"check figure markers, {len(blocks)} hxs blocks and {count} paired figures")
    if len(re.findall(r"^[ \t]*<!-- data\b", prose, re.M)) != sum(
        m[2] is not None and previous_line(m).startswith("<!-- data") for m in blocks
    ):
        raise ValueError("A table marker must directly precede an illustrated hxs block")
    return blocks


def previous_line(match):
    text, end = match.string, match.start()
    start = text.rfind("\n", 0, max(0, end - 1)) + 1
    return text[start:end].strip()


def figure_table(md, match):
    """Use the table named directly above this block, or the optional page TSV."""
    marker = previous_line(match)
    if marker.startswith("<!-- data"):
        name = r"[A-Za-z_][A-Za-z_0-9]*"
        table = re.fullmatch(rf"<!-- data (?:({name})/)?({name}) -->", marker)
        if not table:
            raise ValueError(f"invalid table marker: {marker}")
        sidecar = md.parent / (table[1] or md.stem) / f"{table[2]}.tsv"
    else:
        sidecar = md.with_suffix(".tsv")
        if not sidecar.is_file():
            return None
    return sidecar


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def goldens(path=ROOT / "tests/golden/topics.tsv"):
    """The reviewed canvas and SHA-256 of the complete UTF-8 output per example."""
    header, *lines = read(path).splitlines()
    if header != "file\tlabel\twidth\theight\tsha256":
        raise ValueError(f"Invalid illustration header in {path}")
    entries = {}
    for line in lines:
        file, label, width, height, digest = line.split("\t")
        key = (file, label)
        size = float(width), float(height)
        if (key in entries or not all(math.isfinite(n) and n > 0 for n in size)
                or not re.fullmatch("[a-f0-9]{64}", digest)):
            raise ValueError(f"Invalid or duplicate illustration in {path}: {file} ({label})")
        entries[key] = (*size, digest)
    return entries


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


def example_tables(source: Path) -> list[Path]:
    """A gallery bundle keeps all its input tables beside its metadata and source."""
    if source.absolute().parent.name == source.stem and source.with_suffix(".toml").is_file():
        return sorted(source.parent.glob("*.tsv"))
    return []


def compile_hxs(path: Path, table: Path | None = None) -> str:
    """Run the local compiler with the same tables as the browser."""
    binary = hxs_binary()
    if binary is None:
        raise SystemExit("Missing hxs executable. Run cargo build first.")
    command = [binary, path, "--stdout"]
    for data in [table] if table is not None else example_tables(path):
        command.extend(["--data", data])
    done = subprocess.run(command, capture_output=True, encoding="utf-8")
    if done.returncode != 0:
        raise SystemExit(f"{path}: {done.stdout}{done.stderr}")
    return done.stdout


def compile_example(code: str, table: Path | None) -> str:
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "main.hxs"
        path.write_bytes(code.encode("utf-8"))
        return compile_hxs(path, table)


def from_markdown(path: Path, only=None) -> list[tuple[str, str]]:
    """Compile the selected examples in page order, excluding standalone blocks."""
    found = []
    try:
        blocks = example_blocks(read(path), require_figures=path.parent.name in ("charts", "topics"))
        for block in blocks:
            code, name = block.groups()
            if name and (only is None or name in only):
                try:
                    svg = compile_example(code, figure_table(path, block))
                except SystemExit as error:
                    raise SystemExit(f"{path} ({name}): {error}") from error
                found.append((name, svg))
    except ValueError as error:
        raise SystemExit(f"{path}: {error}") from error
    return found


def as_figure(path: Path, only=None) -> list[tuple[str, str]]:
    """Whatever the suffix is, give back (name, SVG) pairs."""
    if path.suffix == ".md":
        return from_markdown(path, only)
    if only is not None and path.stem not in only:
        return []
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
