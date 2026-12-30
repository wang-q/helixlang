"""Assemble the notices distributed with a compiler containing math fonts."""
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
    return b"\n".join(path.read_bytes() for path in paths)


if __name__ == "__main__":
    (ROOT / "target" / NAME).write_bytes(notices())
