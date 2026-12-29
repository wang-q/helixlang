"""Build supported configurations and check dependencies of each workspace member."""
import json
import subprocess

wasm = ["--manifest-path", "skills/helixlang/maintain/wasm/Cargo.toml",
        "--target", "wasm32-unknown-unknown"]
root = ["-p", "helixlang"]
minimal = [*root, "--no-default-features"]
expr_versions = set()


def dependencies(options):
    tree = subprocess.check_output([
        "cargo", "tree", "--locked", "--edges", "normal", "--prefix", "none",
        "--format", "{p} {f}", *options,
    ], text=True)
    packages = [line.split() for line in tree.splitlines() if line.strip()]
    names = {p[0] for p in packages}
    expr_versions.update(p[1] for p in packages if p[0] == "helixexpr")
    if ("helixexpr" not in names and "helixlang-math-syntax" not in options) or "helixtsv" in names:
        raise SystemExit(f"Expected HelixExpr without helixtsv for {options}")
    if "test-support" in tree:
        raise SystemExit(f"Compiler test fixtures enabled for {options}")
    return names


for manifest in [[], wasm[:2]]:
    graph = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1", "--all-features", *manifest,
    ]))
    old = [p["name"] for p in graph["packages"] if p["name"].startswith("ratex-")]
    if old:
        raise SystemExit(f"Unexpected RaTeX packages for {manifest}: {old}")


for options, cli, raster in [
    (root, True, True),
    (minimal, False, False),
    (minimal + ["--features", "png"], False, True),
    (wasm, False, True),
]:
    subprocess.run(["cargo", "build", "--locked", *options], check=True)
    if "--no-default-features" in options:
        subprocess.run(["cargo", "check", "--locked", "--tests", *options], check=True)
    names = dependencies(options)
    for package, expected in [("helixlang-engine", True), ("helixlang-figure", True),
                              ("helixlang-syntax", True), ("helixlang-math", True),
                              ("helixlang-math-syntax", True),
                              ("clap", cli), ("terminal_size", cli), ("tiny-skia", raster),
                              ("png", raster), ("unicode-width", raster), ("flate2", raster)]:
        if (package in names) != expected:
            problem = "Missing" if expected else "Unexpected"
            raise SystemExit(f"{problem} dependency {package} for {options}")

writers = {"helixlang", "clap", "terminal_size", "tiny-skia", "pdf-writer", "subsetter"}
figure = {"helixlang-figure"}
math_syntax = {"helixlang-math-syntax"}
for package, siblings in [
    ("helixlang-engine", figure | math_syntax | {"helixlang-math", "helixlang-syntax"}),
    ("helixlang-syntax", figure),
    ("helixlang-math", figure | math_syntax),
    ("helixlang-figure", set()),
    ("helixlang-math-syntax", set()),
]:
    names = dependencies(["-p", package])
    actual = {name for name in names if name.startswith("helixlang-")} - {package}
    if actual != siblings:
        raise SystemExit(f"Unexpected workspace graph for {package}: {sorted(actual)}")
    unexpected = names & writers
    if package != "helixlang-engine":
        unexpected.update(names & {"kurbo", "linesweeper"})
    if package == "helixlang-math-syntax":
        unexpected.update(names - {package})
    if unexpected:
        raise SystemExit(f"Unexpected dependencies of {package}: {sorted(unexpected)}")

if len(expr_versions) != 1:
    raise SystemExit(f"Native and WASM builds must share one helixexpr version: {sorted(expr_versions)}")
