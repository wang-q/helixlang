"""Build the supported Cargo configurations and check normal dependencies."""
import subprocess

wasm = ["--manifest-path", "skills/helixlang/maintain/wasm/Cargo.toml",
        "--target", "wasm32-unknown-unknown"]
minimal = ["--no-default-features"]
expr_versions = set()
for options, cli, raster in [
    ([], True, True),
    (minimal, False, False),
    (minimal + ["--features", "png"], False, True),
    (wasm, False, False),
]:
    subprocess.run(["cargo", "build", "--locked", *options], check=True)
    if "--no-default-features" in options:
        subprocess.run(["cargo", "check", "--locked", "--tests", *options], check=True)
    tree = subprocess.check_output(["cargo", "tree", "--locked", "--edges", "normal",
                                    "--prefix", "none", *options], text=True)
    packages = [line.split() for line in tree.splitlines() if line.strip()]
    names = {p[0] for p in packages}
    expr_versions.update(p[1] for p in packages if p[0] == "helixexpr")
    for package, expected in [("helixexpr", True), ("helixtsv", False),
                              ("clap", cli), ("tiny-skia", raster), ("png", raster)]:
        if (package in names) != expected:
            problem = "Missing" if expected else "Unexpected"
            raise SystemExit(f"{problem} dependency {package} for {options}")

if len(expr_versions) != 1:
    raise SystemExit(f"Native and WASM builds must share one helixexpr version: {sorted(expr_versions)}")
