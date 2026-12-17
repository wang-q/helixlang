"""Build the supported Cargo configurations and check normal dependencies."""
import subprocess

wasm = ["--manifest-path", "skills/helixlang/maintain/wasm/Cargo.toml",
        "--target", "wasm32-unknown-unknown"]
minimal = ["--no-default-features"]
for options, cli, raster in [
    ([], True, True),
    (minimal, False, False),
    (minimal + ["--features", "png"], False, True),
    (wasm, False, False),
]:
    subprocess.run(["cargo", "build", "--locked", *options], check=True)
    tree = subprocess.check_output(["cargo", "tree", "--locked", "--edges", "normal",
                                    "--prefix", "none", *options], text=True)
    names = {line.split()[0] for line in tree.splitlines() if line.strip()}
    for package, expected in [("clap", cli), ("tiny-skia", raster), ("png", raster)]:
        if (package in names) != expected:
            raise SystemExit(f"Unexpected dependency {package} for {options}")
