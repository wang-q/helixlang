"""Build the release compiler and verify the standalone skill with that binary."""

import math_notices
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/helixlang"
DIST = ROOT / "target/wasm-dist"


def tracked(*directories):
    """Keep local copies of generated files out of release artifacts."""
    files = subprocess.check_output(["git", "ls-files", "-z", *directories], cwd=ROOT)
    for name in files.split(b"\0"):
        if name:
            path = ROOT / os.fsdecode(name)
            if path.suffix == ".wasm":
                raise ValueError(f"Remove tracked compiler binary: {path}")
            yield path


def package(tmp):
    """Return the release WASM and an isolated installation for host tests."""
    manifest = SKILL / "maintain/wasm/Cargo.toml"
    subprocess.run(["node", SKILL / "tools/lint.mjs", "--self-test"], cwd=ROOT, check=True)
    subprocess.run([
        "cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown",
        "--target-dir", "target", "--manifest-path", manifest,
    ], cwd=ROOT, check=True)
    wasm = ROOT / "target/wasm32-unknown-unknown/release/hxswasm.wasm"
    subprocess.run(["node", SKILL / "maintain/verify_golden.mjs", "--wasm", wasm], cwd=ROOT, check=True)
    subprocess.run(["node", SKILL / "tools/selftest.mjs"], cwd=ROOT, check=True,
                   env={**os.environ, "HXS_WASM": str(wasm)})

    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir(parents=True)
    shutil.copyfile(wasm, DIST / wasm.name)
    (DIST / math_notices.NAME).write_bytes(math_notices.notices(manifest))
    archive = DIST / "helixlang-skill.zip"
    with ZipFile(archive, "w", compression=ZIP_DEFLATED) as bundle:
        for path in tracked("skills/helixlang"):
            bundle.write(path, path.relative_to(SKILL.parent))
        bundle.write(DIST / math_notices.NAME, f"helixlang/{math_notices.NAME}")
        bundle.write(wasm, "helixlang/bin/hxswasm.wasm")

    with ZipFile(archive) as bundle:
        if any(name.startswith("helixlang/library/") for name in bundle.namelist()):
            raise SystemExit("The WASM compiler must work without external standard libraries")
        bundle.extractall(tmp)
    env = os.environ.copy()
    env.pop("HXS_WASM", None)
    subprocess.run(["node", "helixlang/tools/selftest.mjs"], cwd=tmp, env=env, check=True)
    return DIST / wasm.name, Path(tmp) / "helixlang"


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        package(tmp)
