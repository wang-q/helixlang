"""Assemble drawing and font notices and TeX sources for CLI and WASM archives."""
from pathlib import Path

from locked_packages import ROOT, metadata, registry_source

NAME = "MATH-LICENSES.txt"


def notices(manifest=ROOT / "Cargo.toml"):
    graph = metadata("--manifest-path", manifest)
    ir = registry_source(graph, "helixdraw-ir")
    fonts = ir / "assets/fonts"
    typeset = registry_source(graph, "helixdraw-typeset")
    render = registry_source(graph, "helixdraw-render")
    syntax, = (Path(p["manifest_path"]).parent for p in graph["packages"] if p["name"] == "helixtex")
    paths = [
        ir / "LICENSE",
        *(fonts / f"OFL-{name}.txt" for name in ("Arimo", "Liberation", "Noto", "Tinos")),
        render / "NOTICE", ir / "NOTICE", typeset / "NOTICE",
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
