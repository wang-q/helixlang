"""Build one compiler for the Pages site and the standalone skill release."""

import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile


ROOT = Path(__file__).resolve().parents[1]
SKILL = ROOT / "skills/helixlang"
DIST = ROOT / "target/wasm-dist"


def main():
    os.chdir(ROOT)
    subprocess.run(["node", SKILL / "tools/lint.mjs", "--self-test"], check=True)
    subprocess.run([
        "cargo", "build", "--locked", "--release", "--target", "wasm32-unknown-unknown",
        "--target-dir", "target", "--manifest-path", SKILL / "maintain/wasm/Cargo.toml",
    ], check=True)
    wasm = ROOT / "target/wasm32-unknown-unknown/release/hxswasm.wasm"
    subprocess.run(["node", SKILL / "maintain/verify_golden.mjs", "--wasm", wasm], check=True)
    subprocess.run(["node", SKILL / "tools/selftest.mjs"], check=True,
                   env={**os.environ, "HXS_WASM": str(wasm)})

    # Only ship tracked files, even when building in a developer's checkout.
    files = subprocess.check_output(["git", "ls-files", "-z", "docs", "skills/helixlang", "library"])
    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir(parents=True)
    shutil.copyfile(wasm, DIST / wasm.name)
    pages = DIST / "pages"
    archive = DIST / "helixlang-skill.zip"
    with ZipFile(archive, "w", compression=ZIP_DEFLATED) as bundle:
        for name in files.rstrip(b"\0").split(b"\0"):
            path = ROOT / os.fsdecode(name)
            if path.suffix == ".wasm":
                raise ValueError(f"Remove tracked compiler binary: {path}")
            if path.is_relative_to(SKILL):
                bundle.write(path, path.relative_to(SKILL.parent))
                continue
            if path.is_relative_to(ROOT / "library"):
                dest = pages / path.relative_to(ROOT)
                bundle.write(path, Path("helixlang") / path.relative_to(ROOT))
            else:
                dest = pages / path.relative_to(ROOT / "docs")
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, dest)
        bundle.write(wasm, "helixlang/bin/hxswasm.wasm")
    subprocess.run([
        sys.executable, "docs/gallery/tools/gallery.py",
        "--src", pages / "topics", "--out", pages / "gallery/data.js",
    ], check=True)
    shutil.copyfile(wasm, pages / "gallery" / wasm.name)

    # Invalidate both browser caches when the bundled compiler changes.
    version = hashlib.sha256(wasm.read_bytes()).hexdigest()[:16]
    for filename in ("index.html", "play.js"):
        page = pages / "gallery" / filename
        page.write_bytes(page.read_bytes().replace(b"__WASM_VERSION__", version.encode()))

    with tempfile.TemporaryDirectory() as tmp, ZipFile(archive) as bundle:
        for lib in ("marks.hxs", "groups.hxs"):
            if bundle.read(f"helixlang/library/{lib}") != (ROOT / "library" / lib).read_bytes():
                raise SystemExit(f"Unexpected {lib} in skill archive")
        bundle.extractall(tmp)
        env = os.environ.copy()
        env.pop("HXS_WASM", None)
        subprocess.run(["node", "tools/test_gallery.mjs", pages / "gallery",
                        Path(tmp) / "helixlang"], env=env, check=True)
        subprocess.run(["node", "helixlang/tools/selftest.mjs"], cwd=tmp, env=env, check=True)


if __name__ == "__main__":
    main()
