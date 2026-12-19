"""Check the HelixLang snapshot and test both hosts with the sibling helixexpr."""
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]
expr = root.parent / "helixexpr"
tva = root.parent / "tva"
tests = root / "crates/expr-check/tests"


def check_ports(source):
    """Match old unit tests to runnable tests. This checks names, not equivalence."""
    import csv

    with (expr / "tests/fixtures/tva_test_map.tsv").open(encoding="utf-8") as entries:
        rows = list(csv.DictReader(entries, delimiter="\t"))
    redirects = {(r["source"], r["test"]): r["target"] for r in rows}
    if len(rows) != len(redirects):
        raise SystemExit("Duplicate tva test mapping")
    available = set()
    for suite in ("syntax", "ported"):
        listing = subprocess.check_output(
            ["cargo", "test", "--locked", "--test", suite, "--", "--list"],
            cwd=expr, text=True)
        available.update(re.findall(r"^(.+): test$", listing, re.MULTILINE))
    total = 0
    for path in sorted(source.rglob("*.rs")):
        key = path.relative_to(source).as_posix()
        module = {"mod.rs": "program", "runtime/mod.rs": "runtime",
                  "functions/mod.rs": "registry", "functions/io.rs": "host"}.get(
                      key, path.parent.name if path.stem == "mod" else path.stem)
        for name in re.findall(r"#\[test\]\s*fn (\w+)", path.read_text(encoding="utf-8")):
            target = redirects.pop((key, name), f"{module}::{name}")
            if target not in available:
                raise SystemExit(f"No port for {key}::{name} ({target})")
            total += 1
    if redirects or total != 935:
        raise SystemExit(f"Check test inventory ({total} tests, stale entries: {redirects})")
    print(f"Found {total - len(rows)} same-name and {len(rows)} mapped tva tests")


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


def check_snapshot():
    snapshot = root / "crates/helix-expr"
    # Each project owns its workspace. Only the standalone one includes hxe.
    manifest = tomllib.loads((expr / "Cargo.toml").read_text(encoding="utf-8"))
    manifest.pop("workspace")
    if tomllib.loads((snapshot / "Cargo.toml").read_text(encoding="utf-8")) != manifest:
        raise SystemExit("Library manifest differs from helixexpr")
    subprocess.run(["git", "diff", "--no-index", "--exit-code",
                    snapshot / "src", expr / "src"], check=True)

    # The conformance suite reads the standalone specification at compile time.
    def files(folder):
        return {p.relative_to(folder) for p in (folder / "tests").rglob("*") if p.is_file()}

    standalone = {Path("tests/conformance.rs"), Path("tests/fixtures/conformance_entries.rs")}
    expected = {p for p in files(expr) - standalone if Path("tests/conformance") not in p.parents}
    different = expected ^ files(snapshot)
    if different:
        raise SystemExit(f"Check snapshot test files: {sorted(map(str, different))}")
    for path in sorted(expected):
        if (snapshot / path).read_bytes() != (expr / path).read_bytes():
            raise SystemExit(f"Snapshot differs from helixexpr: {path}")
    subprocess.run(["cargo", "test", "--locked", "-p", "helix-expr",
                    "--test", "conformance", "--", "--quiet"], cwd=expr, check=True)


check_snapshot()

# Keep the migration table and the cross-evaluator fixtures in step with tva.
registry = subprocess.check_output(
    ["git", "show", "HEAD:src/libs/expr/functions/mod.rs"], cwd=tva, text=True
).split("#[cfg(test)]")[0]
registered = set(re.findall(r'self\.register\(\s*"([^"]+)"', registry))
migration = (expr / "docs/MIGRATION.md").read_text(encoding="utf-8")
rows = re.findall(r"^\| `(\w+)` \| (.+?) \|$", migration, re.MULTILINE)
if len(rows) != len(registered) or set(dict(rows)) != registered:
    raise SystemExit("Migration table differs from the tva registry")
shared = {name for name, status in rows if status != "标准环境"}
fixtures = (tests / "shared/tva.rs").read_text(encoding="utf-8")
cases = fixtures.split("for source in [", 1)[1].split("] {", 1)[0]
covered = set(re.findall(r'"(\w+)\(', cases))
if shared != covered:
    raise SystemExit(f"Check shared function examples: {sorted(shared ^ covered)}")
environment = fixtures.split("fn tva_host_registry()", 1)[1].split("for name in [", 1)[1].split("]", 1)[0]
if set(re.findall(r'"(\w+)"', environment)) != registered - shared:
    raise SystemExit("Check standard environment function coverage")
print(f"Checking {len(shared)} pure and {len(registered)-len(shared)} environment functions")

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
    check_ports(table / "src/libs/expr")
    run(table, tests / "shared/tva.rs")
    # Also run the original tests against the archived tva implementation.
    subprocess.run(["cargo", "test", "--lib", "--target-dir", root / "target/expr-hosts",
                    "--", "libs::expr::", "--quiet"], cwd=table, check=True)
