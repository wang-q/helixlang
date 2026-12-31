"""Assemble notices and embedded TeX sources for the CLI and WASM archives."""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
NAME = "MATH-LICENSES.txt"


def notices():
    math = ROOT / "crates/helixlang-math"
    ir = ROOT / "crates/helixlang-ir"
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=ROOT,
    ))
    syntax, = (Path(p["manifest_path"]).parent for p in metadata["packages"] if p["name"] == "helixtex")
    paths = [
        ROOT / "crates/helixlang-render/NOTICE", ir / "NOTICE", math / "NOTICE",
        syntax / "NOTICE", math / "LICENSE-RaTeX",
        math / "LICENSE-KaTeX", syntax / "LICENSE-Unicode",
        ir / "assets/fonts/math/FONT_NOTICE.txt", ir / "assets/fonts/math/OFL.txt",
    ]
    # The registry's formula-only release predates the embedded package.
    assets = ROOT / "crates/helixlang-syntax/src/tex/compat/package/assets"
    sections = [path.read_bytes() for path in paths]
    for name in ("README.md", "lppl-1-3c.txt", "mhchem.sty", "helixtex.tex"):
        sections.append(f"--- {name} ---\n".encode() + (assets / name).read_bytes())
    return b"\n".join(sections)


if __name__ == "__main__":
    (ROOT / "target" / NAME).write_bytes(notices())
