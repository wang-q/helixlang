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
    standalone = any(p in options for p in (
        "helixtex", "helixlang-ir", "helixlang-geometry", "helixlang-math", "helixlang-render",
    ))
    if ("helixexpr" in names) == standalone or "helixtsv" in names:
        raise SystemExit(f"Unexpected expression or TSV dependencies for {options}")
    if "test-support" in tree:
        raise SystemExit(f"Compiler test fixtures enabled for {options}")
    return names


tex_ids = set()
for manifest in [[], wasm[:2]]:
    graph = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version", "1", "--all-features", *manifest,
    ]))
    tex, = (p for p in graph["packages"] if p["name"] == "helixtex")
    if not (tex["source"] or "").startswith("registry+"):
        raise SystemExit(f"Expected a registry HelixTeX dependency for {manifest}")
    tex_ids.add(tex["id"])
    consumers = {p["name"] for p in graph["packages"]
                 if any(d["name"] == "helixtex" for d in p["dependencies"])}
    if consumers != {"helixlang-syntax"}:
        raise SystemExit(f"Unexpected direct HelixTeX consumers for {manifest}: {sorted(consumers)}")
    old = [p["name"] for p in graph["packages"] if p["name"].startswith("ratex-")]
    if old:
        raise SystemExit(f"Unexpected RaTeX packages for {manifest}: {old}")


if len(tex_ids) != 1:
    raise SystemExit(f"Native and WASM builds must share one HelixTeX package: {sorted(tex_ids)}")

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
                              ("helixlang-ir", True), ("helixlang-geometry", True),
                              ("helixlang-render", True),
                              ("helixlang-syntax", True), ("helixlang-math", True),
                              ("helixtex", True),
                              ("clap", cli), ("terminal_size", cli), ("tiny-skia", raster),
                              ("png", raster), ("unicode-width", raster), ("flate2", raster)]:
        if (package in names) != expected:
            problem = "Missing" if expected else "Unexpected"
            raise SystemExit(f"{problem} dependency {package} for {options}")

writers = {"helixlang", "clap", "terminal_size", "tiny-skia", "pdf-writer", "subsetter"}
ir = {"helixlang-ir"}
geometry = ir | {"helixlang-geometry"}
figure = geometry | {"helixlang-figure"}
math_syntax = {"helixtex"}
for package, siblings in [
    ("helixlang-engine", figure | math_syntax | {"helixlang-math", "helixlang-syntax"}),
    ("helixlang-syntax", geometry | math_syntax),
    ("helixlang-math", ir),
    ("helixlang-figure", geometry),
    ("helixlang-geometry", ir),
    ("helixlang-ir", set()),
    ("helixtex", set()),
]:
    names = dependencies(["-p", package])
    actual = {name for name in names if name.startswith("helixlang-") or name == "helixtex"} - {package}
    if actual != siblings:
        raise SystemExit(f"Unexpected workspace graph for {package}: {sorted(actual)}")
    unexpected = names & writers
    if package != "helixlang-engine":
        unexpected.update(names & {"kurbo", "linesweeper"})
    if package in ("helixlang-ir", "helixlang-geometry"):
        unexpected.update(names - {package, "ttf-parser"} - siblings)
    if package == "helixtex":
        unexpected.update(names - {package})
    if unexpected:
        raise SystemExit(f"Unexpected dependencies of {package}: {sorted(unexpected)}")

for raster in (False, True):
    options = ["-p", "helixlang-render"]
    if raster:
        options.extend(["--features", "png"])
    subprocess.run(["cargo", "test", "--locked", *options], check=True)
    names = dependencies(options)
    actual = {name for name in names if name.startswith("helix")} - {"helixlang-render"}
    if actual != geometry or names & {"clap", "terminal_size", "linesweeper"}:
        raise SystemExit(f"Unexpected writer dependencies for {options}: {sorted(names)}")
    for package in ["tiny-skia", "png", "unicode-width", "flate2"]:
        if (package in names) != raster:
            raise SystemExit(f"Unexpected raster configuration for {package} in {options}")

if len(expr_versions) != 1:
    raise SystemExit(f"Native and WASM builds must share one helixexpr version: {sorted(expr_versions)}")
