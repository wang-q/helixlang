"""Assemble the notices distributed with a compiler containing math fonts."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "MATH-LICENSES.txt"


def notices():
    math = ROOT / "crates/helixlang-math"
    syntax = ROOT / "crates/helixlang-math-syntax"
    paths = [
        math / "NOTICE", syntax / "NOTICE", math / "LICENSE-RaTeX",
        math / "LICENSE-KaTeX", syntax / "LICENSE-Unicode",
        math / "fonts/FONT_NOTICE.txt", math / "fonts/OFL.txt",
    ]
    return b"\n".join(path.read_bytes() for path in paths)


if __name__ == "__main__":
    (ROOT / "target" / NAME).write_bytes(notices())
