"""Check the HelixLang snapshot and test both hosts with the sibling helixexpr."""
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
expr = root.parent / "helixexpr"
tva = root.parent / "tva"
tests = root / "crates/expr-check/tests"


def run(folder, source):
    with (folder / "Cargo.toml").open("a", encoding="utf-8") as out:
        out.write(f"""
[dev-dependencies.helix-expr]
path = "{expr.as_posix()}"

[[test]]
name = "helixexpr"
path = "{source.as_posix()}"
""")
    subprocess.run(["cargo", "test", "--test", "helixexpr", "--target-dir",
                    root / "target/expr-hosts"], cwd=folder, check=True)


for name in ("Cargo.toml", "src", "tests"):
    subprocess.run(["git", "diff", "--no-index", "--exit-code",
                    root / "crates/helix-expr" / name, expr / name], check=True)

with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    drawing = folder / "drawing"
    drawing.mkdir()
    (drawing / "Cargo.toml").write_text(f"""
[package]
name = "expr-check"
version = "0.0.0"
edition = "2024"

[dev-dependencies.helixlang]
path = "{root.as_posix()}"
default-features = false
""", encoding="utf-8")
    run(drawing, tests / "drawing.rs")

    table = folder / "tva"
    table.mkdir()
    subprocess.run(["git", "archive", "--format=tar", "-o", folder / "src.tar",
                    "HEAD"], cwd=tva, check=True)
    subprocess.run(["tar", "xf", folder / "src.tar"], cwd=table, check=True)
    run(table, tests / "shared/tva.rs")
