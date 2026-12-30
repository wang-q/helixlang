"""Test each archive from cargo package --workspace outside the checkout."""

import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parent.parent


def check_contents(packages):
    license_text = (ROOT / "LICENSE").read_bytes()
    for name, path in packages.items():
        if (path / "LICENSE").read_bytes() != license_text:
            raise SystemExit(f"Incorrect license in {name}")
    sources = {"helixlang-math": ROOT / "crates/helixlang-math", "helixtex": ROOT / "vendor/helixtex"}
    for name in sources:
        for license in ["LICENSE-KaTeX", "LICENSE-RaTeX", "NOTICE"]:
            if (packages[name] / license).read_bytes() != (sources[name] / license).read_bytes():
                raise SystemExit(f"Incorrect {license} in {name}")
    fonts = packages["helixlang-math"] / "fonts"
    for name, file in [
        ("helixtex", "LICENSE-Unicode"),
        ("helixlang-math", "fonts/OFL.txt"),
        ("helixlang-math", "fonts/FONT_NOTICE.txt"),
    ]:
        if (packages[name] / file).read_bytes() != (sources[name] / file).read_bytes():
            raise SystemExit(f"Incorrect {file} in {name}")
    if len(list(fonts.glob("*.ttf"))) != 20:
        raise SystemExit("Expected 20 embedded math fonts")
    for folder, owner in [
        ("assets/fonts", "helixlang-figure"),
        ("library", "helixlang-syntax"),
        ("fonts", "helixlang-math"),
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
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT,
    ))
    target = Path(metadata["target_directory"])
    with tempfile.TemporaryDirectory(prefix="helixlang-packages-") as tmp:
        packages = {}
        for package in metadata["packages"]:
            stem = f"{package['name']}-{package['version']}"
            with tarfile.open(target / "package" / f"{stem}.crate") as archive:
                archive.extractall(tmp, filter="data")
            packages[package["name"]] = Path(tmp) / stem
        check_contents(packages)
        for path in packages.values():
            test_archive(path, packages, target / "package-tests")


if __name__ == "__main__":
    main()
