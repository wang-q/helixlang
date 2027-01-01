"""Test each archive from cargo package --workspace outside the checkout."""

import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib

from locked_packages import ROOT, metadata, registry_source


def locked_drawing_packages(path):
    with (path / "Cargo.lock").open("rb") as file:
        entries = tomllib.load(file)["package"]
    return [p for p in entries if p["name"].startswith("helixdraw-")]


def check_contents(packages, ir):
    license_text = (ROOT / "LICENSE").read_bytes()
    drawing = locked_drawing_packages(ROOT)
    ir_and_geometry = [p for p in drawing if p["name"] in ("helixdraw-ir", "helixdraw-geometry")]
    for name, path in packages.items():
        if (path / "LICENSE").read_bytes() != license_text:
            raise SystemExit(f"Incorrect license in {name}")
        expected = drawing if name in ("helixlang", "helixlang-engine") else ir_and_geometry
        if locked_drawing_packages(path) != expected:
            raise SystemExit(f"Unexpected HelixDraw lock entries in {name}")
        if (path / "assets/fonts").is_dir() or any(path.rglob("*.ttf")):
            raise SystemExit(f"Unexpected copy of fonts in {name}")
    render = ROOT / "crates/helixlang-render"
    for file in ["LICENSE-KaTeX", "LICENSE-RaTeX", "NOTICE"]:
        if (packages["helixlang-render"] / file).read_bytes() != (render / file).read_bytes():
            raise SystemExit(f"Incorrect {file} in helixlang-render")
    assets = Path("src/tex/compat/package/assets")
    bundled = packages["helixlang-syntax"] / assets
    original = ROOT / "crates/helixlang-syntax" / assets
    for file in ("README.md", "lppl-1-3c.txt", "mhchem.sty", "helixtex.tex"):
        if (bundled / file).read_bytes() != (original / file).read_bytes():
            raise SystemExit(f"Incorrect {file} in helixlang-syntax")
    fonts = ir / "assets/fonts"
    if len(list(fonts.glob("*.ttf"))) != 12 or len(list((fonts / "math").glob("*.ttf"))) != 20:
        raise SystemExit("Expected 12 text and 20 math font files")
    for folder, owner in [
        ("library", "helixlang-syntax"),
        ("tests/golden", "helixlang"),
    ]:
        found = [name for name, path in packages.items() if (path / folder).is_dir()]
        if found != [owner]:
            raise SystemExit(f"Expected {folder} in {owner} alone, found {found}")


def test_archive(path, packages, target):
    # Cargo writes registry dependencies to the packaged manifest and lock.
    # Resolve only the unpublished siblings to this round's extracted archives.
    lock = path / "Cargo.lock"
    sections = lock.read_text(encoding="utf-8").split("[[package]]")
    patches = []
    for index, section in enumerate(sections[1:], 1):
        name = section.split('"', 2)[1]
        if name in packages and packages[name] != path:
            patches.extend(["--config", f"patch.crates-io.{name}.path={json.dumps(str(packages[name]))}"])
            sections[index] = "".join(
                line for line in section.splitlines(keepends=True)
                if not line.startswith(("source = ", "checksum = "))
            )

    # Keep every external version, source and checksum under --locked.
    with lock.open("w", encoding="utf-8", newline="\n") as file:
        file.write("[[package]]".join(sections))
    subprocess.run(
        ["cargo", "test", "--locked", "--offline", *patches],
        cwd=path, env={**os.environ, "CARGO_TARGET_DIR": str(target)}, check=True,
    )


def main():
    graph = metadata()
    target = Path(graph["target_directory"])
    with tempfile.TemporaryDirectory(prefix="helixlang-packages-") as tmp:
        packages = {}
        for package in graph["packages"]:
            if package["id"] not in graph["workspace_members"]:
                continue
            stem = f"{package['name']}-{package['version']}"
            with tarfile.open(target / "package" / f"{stem}.crate") as archive:
                archive.extractall(tmp, filter="data")
            packages[package["name"]] = Path(tmp) / stem
        check_contents(packages, registry_source(graph, "helixdraw-ir"))
        # Each extraction has new source paths. Share artifacts only within this run.
        with tempfile.TemporaryDirectory(dir=target, prefix="package-tests-") as build:
            for path in packages.values():
                test_archive(path, packages, Path(build))


if __name__ == "__main__":
    main()
