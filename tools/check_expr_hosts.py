"""Check the HelixLang snapshot and test both hosts with the sibling helixexpr."""
from pathlib import Path
import re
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

# Keep the migration table and the cross-evaluator fixtures in step with tva.
registry = subprocess.check_output(
    ["git", "show", "HEAD:src/libs/expr/functions/mod.rs"], cwd=tva, text=True
).split("#[cfg(test)]")[0]
registered = set(re.findall(r'self\.register\(\s*"([^"]+)"', registry))
migration = (expr / "docs/MIGRATION.md").read_text(encoding="utf-8")
rows = re.findall(r"^\| `(\w+)` \| (.+?) \|$", migration, re.MULTILINE)
if len(rows) != len(registered) or set(dict(rows)) != registered:
    raise SystemExit("Migration table differs from the tva registry")
shared = {name for name, status in rows if status != "宿主"}
fixtures = (tests / "shared/tva.rs").read_text(encoding="utf-8")
cases = fixtures.split("for source in [", 1)[1].split("] {", 1)[0]
covered = set(re.findall(r'"(\w+)\(', cases))
if shared != covered:
    raise SystemExit(f"Check shared function examples: {sorted(shared ^ covered)}")
print(f"Checking {len(shared)} shared functions from {len(registered)} tva registrations")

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
    # Keep private AST, registry, cache and evaluator tests in their original crate.
    subprocess.run(["cargo", "test", "--lib", "--target-dir", root / "target/expr-hosts",
                    "--", "libs::expr::", "--quiet"], cwd=table, check=True)
