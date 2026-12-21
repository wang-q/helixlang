"""Check the HelixLang snapshot and test both hosts with the sibling helixexpr."""
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

import check_tva_expr

root = Path(__file__).resolve().parents[1]
expr = root.parent / "helixexpr"
tva = root.parent / "tva"
tests = root / "crates/expr-check/tests"
target = root / "target/expr-hosts"
tva_revision = "5cd509f09c506d164b26a2bf8a111ca4e32d8641"


def check_ports(source):
    """Match old unit tests to runnable tests. This checks names, not equivalence."""
    inventory = (expr / "tests/fixtures/tva_original_tests.tsv").read_text(encoding="utf-8")
    original = []
    for path in sorted(source.rglob("*.rs")):
        key = path.relative_to(source).as_posix()
        for name in re.findall(r"#\[test\]\s*fn (\w+)", path.read_text(encoding="utf-8")):
            original.append(f"{key}\t{name}")
    if inventory.splitlines() != ["source\ttest", *sorted(original)]:
        raise SystemExit(f"Original test inventory differs from tva {tva_revision}")
    # Both suites check the inventory and redirects against their actual test names.
    subprocess.run(["cargo", "test", "--locked", "-p", "helixexpr", "--test", "syntax",
                    "--test", "ported", "--", "--quiet"], cwd=expr, check=True)
    print(f"Checked {len(original)} original tva tests")


def check_registry(source):
    registry = (source / "functions/mod.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    registered = set(re.findall(r'self\.register\(\s*"([^"]+)"', registry))
    index = (expr / "docs/functions/README.md").read_text(encoding="utf-8")
    builtin, environment = index.split("\n## 内置函数\n")[1].split("\n## 标准环境\n")
    signature = re.compile(r"^\| \[`(\w+)\(", re.MULTILINE)
    shared = registered.intersection(signature.findall(builtin))
    hosts = registered.intersection(signature.findall(environment))
    if registered - shared != hosts:
        raise SystemExit(f"Check tva and HelixExpr registries: {sorted((registered - shared) ^ hosts)}")
    fixtures = (tests / "shared/tva.rs").read_text(encoding="utf-8")
    examples = fixtures.split("fn shared_functions_match_tva_on_common_inputs()", 1)[1]
    cases = examples.split("for source in [", 1)[1].split("] {", 1)[0]
    covered = set(re.findall(r'"(\w+)\(', cases))
    if shared != covered:
        raise SystemExit(f"Check shared function examples: {sorted(shared ^ covered)}")
    registry_test = fixtures.split("fn tva_host_registry()", 1)[1]
    names = registry_test.split("for name in [", 1)[1].split("]", 1)[0]
    if set(re.findall(r'"(\w+)"', names)) != hosts:
        raise SystemExit("Check standard environment function coverage")
    print(f"Checking {len(shared)} pure and {len(hosts)} environment functions")


def run(folder, source):
    with (folder / "Cargo.toml").open("a", encoding="utf-8") as out:
        out.write(f"""
[dev-dependencies.helixexpr]
path = "{expr.as_posix()}"

[[test]]
name = "helixexpr"
path = "{source.as_posix()}"
""")
    subprocess.run(["cargo", "test", "--test", "helixexpr", "--target-dir", target],
                   cwd=folder, check=True)


def check_snapshot():
    snapshot = root / "crates/helix-expr"
    # Each project owns its workspace. Only the standalone one includes hxe.
    manifest = tomllib.loads((expr / "Cargo.toml").read_text(encoding="utf-8"))
    manifest.pop("workspace")
    if tomllib.loads((snapshot / "Cargo.toml").read_text(encoding="utf-8")) != manifest:
        raise SystemExit("Library manifest differs from helixexpr")
    # These documents are compile-time inputs for doctests and registry checks.
    expected = {Path(name) for name in (
        "README.md", "docs/functions/README.md", "docs/spec/cases.md",
        "docs/host/README.md", "docs/host/rows.md", "docs/host/functions.md",
    )}
    for directory in ("src", "tests"):
        expected.update(path.relative_to(expr)
                        for path in (expr / directory).rglob("*") if path.is_file())
    actual = {path.relative_to(snapshot) for path in snapshot.rglob("*") if path.is_file()}
    different = (expected | {Path("Cargo.toml")}) ^ actual
    if different:
        raise SystemExit(f"Check snapshot files: {sorted(map(str, different))}")
    for path in sorted(expected):
        if (snapshot / path).read_bytes() != (expr / path).read_bytes():
            raise SystemExit(f"Snapshot differs from helixexpr: {path}")
    subprocess.run(["cargo", "test", "--locked", "-p", "helixexpr", "--lib",
                    "--test", "conformance", "--", "--quiet"], cwd=expr, check=True)


check_snapshot()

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
                    tva_revision], cwd=tva, check=True)
    subprocess.run(["tar", "xf", folder / "src.tar"], cwd=table, check=True)
    check_ports(table / "src/libs/expr")
    check_registry(table / "src/libs/expr")
    run(table, tests / "shared/tva.rs")
    # Also run the original tests against the archived tva implementation.
    subprocess.run(["cargo", "test", "--lib", "--target-dir", target,
                    "--", "libs::expr::", "--quiet"], cwd=table, check=True)

    # Cargo built this exact TVA revision for CARGO_BIN_EXE_tva in the tests.
    subprocess.run(["cargo", "build", "--locked", "-p", "hxe", "--target-dir", target],
                   cwd=expr, check=True)
    legacy = target / "debug/tva"
    check_tva_expr.check_legacy(legacy)
    check_tva_expr.check_migration(legacy, target / "debug/hxe", table / "docs/data/diamonds.tsv")
