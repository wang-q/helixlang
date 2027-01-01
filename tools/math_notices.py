"""Assemble drawing and font notices and TeX sources for CLI and WASM archives."""
from pathlib import Path

from locked_packages import ROOT, ir_source, metadata

NAME = "MATH-LICENSES.txt"


def notices(manifest=ROOT / "Cargo.toml"):
    graph = metadata("--manifest-path", manifest)
    ir = ir_source(graph)
    fonts = ir / "assets/fonts"
    math = ROOT / "crates/helixlang-math"
    syntax, = (Path(p["manifest_path"]).parent for p in graph["packages"] if p["name"] == "helixtex")
    paths = [
        ir / "LICENSE",
        *(fonts / f"OFL-{name}.txt" for name in ("Arimo", "Liberation", "Noto", "Tinos")),
        ROOT / "crates/helixlang-render/NOTICE", ir / "NOTICE", math / "NOTICE",
        syntax / "NOTICE", ir / "LICENSE-RaTeX",
        ir / "LICENSE-KaTeX", syntax / "LICENSE-Unicode",
        fonts / "math/FONT_NOTICE.txt", fonts / "math/OFL.txt",
    ]
    # The registry's formula-only release predates the embedded package.
    assets = ROOT / "crates/helixlang-syntax/src/tex/compat/package/assets"
    sections = [path.read_bytes() for path in paths]
    for name in ("README.md", "lppl-1-3c.txt", "mhchem.sty", "helixtex.tex"):
        sections.append(f"--- {name} ---\n".encode() + (assets / name).read_bytes())
    return b"\n".join(sections)


if __name__ == "__main__":
    (ROOT / "target" / NAME).write_bytes(notices())
