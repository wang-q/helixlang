"""Check HXS and the original TVA host against the locked HelixExpr crate."""
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

import check_tva_expr

root = Path(__file__).resolve().parents[1]
tva = root.parent / "tva"
tests = root / "tests/expr_host"
tva_tests = root / "tools/tva_expr"
target = root / "target/expr-hosts"
tva_revision = "5cd509f09c506d164b26a2bf8a111ca4e32d8641"


def locked_package():
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1"], cwd=root))
    packages = [p for p in metadata["packages"] if p["name"] == "helixexpr"]
    if len(packages) != 1:
        raise SystemExit("Expected one version of helixexpr")
    package = packages[0]
    path = Path(package["manifest_path"]).parent
    version = package["version"]
    if (package["source"] or "").startswith("registry+"):
        dependency = f'version = "={version}"'
    elif package["source"] is None and path == (root.parent / "helixexpr").resolve():
        dependency = f"path = {json.dumps(str(path), ensure_ascii=False)}"
    else:
        raise SystemExit("Expected the registry release or the sibling helixexpr checkout")
    return path, version, dependency


def check_corpus():
    rows = []
    for line in (expr / "docs/spec/cases.md").read_text(encoding="utf-8").splitlines():
        if line.startswith("| `"):
            source, columns = line[3:].split("` | ", 1)
            stage, kind, _ = columns.split(" | ", 2)
            rows.append((source.replace(r"\|", "|"), stage, kind))
    inputs = [f"{source}\t{stage}" for source, stage, _ in rows]
    if inputs != (tests / "cases.tsv").read_text(encoding="utf-8").splitlines():
        raise SystemExit(f"Check cases.tsv against HelixExpr {version} docs/spec/cases.md")
    print(f"Checked {len(rows)} conformance inputs against HelixExpr {version} ({expr})")
    return rows


def check_commands(folder, rows):
    # hxe supplies a standard environment and a session even without a row.
    hosted = {"version()": version, "if(true,1,print(2))": "1",
              "@__index": "", "default(@__x,0) as @__x": "0"}
    hxs = target / "debug/hxs"
    hxe = target / "debug/hxe"

    def run(command, success, kind):
        result = subprocess.run(command, cwd=folder, stdin=subprocess.DEVNULL,
                                capture_output=True, encoding="utf-8")
        if result.returncode != (0 if success else 1) or (
            not success and (result.stdout or kind not in result.stderr)
        ):
            raise SystemExit(f"{command} on {source!r}: {result}")
        return result.stdout

    for i, (source, stage, kind) in enumerate(rows):
        pure = folder / f"{i}.hxs"
        mixed = folder / f"{i}-mixed.hxs"
        pure.write_bytes(source.encode("utf-8"))
        mixed.write_bytes(("draw circle([0,0],1);\n" + source).encode("utf-8"))
        success = stage == "结果"
        text = run([hxe, "-F", pure], success or source in hosted or source == "date:now()", kind)
        if source == "date:now()" and not re.fullmatch(
                r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?\+00:00\n", text):
            raise SystemExit(f"Expected a UTC timestamp, got {text!r}")
        if source in hosted and text != hosted[source] + "\n":
            raise SystemExit(f"hxe environment changed for {source!r}: {text!r}")
        plain = run([hxs, pure, "--work-limit", "1000000"], success, kind)
        drawn = run([hxs, mixed, "--work-limit", "1000000"], success, kind)
        if pure.with_suffix(".svg").exists() or mixed.with_suffix(".svg").is_file() != success:
            raise SystemExit(f"Unexpected SVG output for {source!r}")
        if not success:
            continue
        if kind == "无返回值":
            if plain or mixed.with_suffix(".svg").name not in drawn:
                raise SystemExit(f"Unexpected figure summary for {source!r}: {plain!r}, {drawn!r}")
        elif not plain or plain != drawn:
            raise SystemExit(f"Drawing changed the result of {source!r}: {plain!r}, {drawn!r}")
    print(f"Checked {len(rows)} programs with hxe, hxs and hxs with a drawing")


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
    print(f"Checked {len(original)} original tva tests")


def check_registry(source):
    registry = (source / "functions/mod.rs").read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    registered = set(re.findall(r'self\.register\(\s*"([^"]+)"', registry))
    index = (expr / "docs/functions/README.md").read_text(encoding="utf-8")
    builtin, environment = index.split("\n## 内置函数\n")[1].split("\n## 标准环境\n")
    signature = re.compile(r"^\| \[`([\w:]+)\(", re.MULTILINE)
    renamed = {"str:len": "char_len", "date:parse": "strptime",
               "date:format": "strftime", "date:now": "now"}

    def legacy_names(names):
        return {renamed.get(name, name.removeprefix("str:")) for name in names}

    shared = registered & legacy_names(signature.findall(builtin))
    hosts = registered & legacy_names(signature.findall(environment))
    if registered - shared != hosts:
        raise SystemExit(f"Check tva and HelixExpr registries: {sorted((registered - shared) ^ hosts)}")
    fixtures = (tva_tests / "tva.rs").read_text(encoding="utf-8")
    examples = fixtures.split("fn shared_functions_match_tva_on_common_inputs()", 1)[1]
    cases = examples.split("for source in [", 1)[1].split("] {", 1)[0]
    covered = legacy_names(re.findall(r'"([\w:]+)\(', cases))
    if shared != covered:
        raise SystemExit(f"Check shared function examples: {sorted(shared ^ covered)}")
    registry_test = fixtures.split("fn tva_host_registry()", 1)[1]
    names = registry_test.split("for name in [", 1)[1].split("]", 1)[0]
    if set(re.findall(r'"(\w+)"', names)) != hosts:
        raise SystemExit("Check standard environment function coverage")
    print(f"Checking {len(shared)} pure and {len(hosts)} environment functions")


def run_tva(folder):
    staged = shutil.copytree(tva_tests, folder / "host")
    for name in ("shared.rs", "inputs.tsv"):
        shutil.copyfile(tests / name, staged / name)
    for name in ("tva_cases.rs", "tva_rows.rs"):
        shutil.copyfile(expr / "tests/fixtures" / name, staged / name)
    with (folder / "Cargo.toml").open("a", encoding="utf-8") as out:
        out.write(f"""
[dev-dependencies.helixexpr]
{dependency}
default-features = false

[[test]]
name = "helixexpr"
path = "host/tva.rs"
""")
    subprocess.run(["cargo", "test", "--test", "helixexpr", "--target-dir", target],
                   cwd=folder, check=True)


expr, version, dependency = locked_package()
cases = check_corpus()
subprocess.run(["cargo", "test", "--locked", "--no-default-features",
                "--test", "expr_host"], cwd=root, check=True)
subprocess.run(["cargo", "test", "--locked", "--target-dir", target,
                "--", "--quiet"], cwd=expr, check=True)

with tempfile.TemporaryDirectory() as tmp:
    folder = Path(tmp)
    for binary, directory in [("hxs", root), ("hxe", expr)]:
        subprocess.run(["cargo", "build", "--locked", "--bin", binary, "--target-dir", target],
                       cwd=directory, check=True)
    check_commands(folder, cases)

    table = folder / "tva"
    table.mkdir()
    subprocess.run(["git", "archive", "--format=tar", "-o", folder / "src.tar",
                    tva_revision], cwd=tva, check=True)
    subprocess.run(["tar", "xf", folder / "src.tar"], cwd=table, check=True)
    check_ports(table / "src/libs/expr")
    check_registry(table / "src/libs/expr")
    run_tva(table)
    # The archived tests clear and count entries in a process-wide parser cache.
    subprocess.run(["cargo", "test", "--locked", "--lib", "--target-dir", target,
                    "--", "libs::expr::", "--test-threads=1", "--quiet"], cwd=table, check=True)

    # Cargo built this exact TVA revision for CARGO_BIN_EXE_tva in the tests.
    legacy = target / "debug/tva"
    check_tva_expr.check_legacy(legacy)
    check_tva_expr.check_migration(legacy, target / "debug/hxe", table / "docs/data/diamonds.tsv")
