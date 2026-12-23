"""Import or compare the pinned MIT library and its upstream tests."""

import argparse
from io import BytesIO
from pathlib import Path
import posixpath
import re
import subprocess
import tempfile
import tomllib
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
UPSTREAM = ROOT.parent / "helixexpr"
REV = "6b379717ebb80a075ee615bf4de843340b9a982e"  # v0.1.1
LIB = Path("vendor/helixexpr")
TESTS = Path("crates/helix-expr")


def bundle_root(name):
    if name.startswith("src/") or name in ("LICENSE", "docs/functions/README.md"):
        return LIB
    return TESTS


def manual_links(name, data, archive):
    """Keep local links within each bundle and pin omitted pages to the same revision."""
    def resolve(match):
        target = posixpath.normpath(posixpath.join(posixpath.dirname(name), match[1]))
        if target in archive and bundle_root(target) == bundle_root(name):
            return match[0]
        return f"](https://github.com/wang-q/helixexpr/blob/{REV}/{target}"

    text = data.decode("utf-8")
    return re.sub(r"\]\(([^():#\s]+\.md|LICENSE)(?=[)#])", resolve, text).encode("utf-8")


def snapshot(folder):
    archive = subprocess.check_output([
        "git", "archive", "--format=zip", REV, "src", "tests", "LICENSE",
        "Cargo.toml", "README.md", "docs/functions/README.md", "docs/spec/cases.md",
        "docs/host/README.md", "docs/host/rows.md", "docs/host/functions.md",
    ], cwd=UPSTREAM)
    with ZipFile(BytesIO(archive)) as files:
        manifest = tomllib.loads(files.read("Cargo.toml").decode())
        host = tomllib.loads((ROOT / "Cargo.toml").read_text())
        for group in ("dependencies", "dev-dependencies"):
            for name, value in manifest[group].items():
                if host[group].get(name) != value:
                    raise SystemExit(f"Check {name} in the root manifest")
        archive_paths = set(files.namelist())
        for name in files.namelist():
            if name.endswith("/") or name == "Cargo.toml":
                continue
            data = files.read(name)
            if name.startswith("src/"):
                # Compile as a module so cargo package includes the same code.
                data = data.replace(b"crate::", b"crate::expr::")
                data = data.replace(b"use helixexpr::", b"use helixlang::expr::")
                if name == "src/lib.rs":
                    data, guide = data.split(b"// Keep each reported snippet", 1)
                    shim = folder / TESTS / "src/lib.rs"
                    shim.parent.mkdir(parents=True, exist_ok=True)
                    shim.write_bytes(b"//! Run upstream examples against the packaged module.\n"
                                     b"pub use helixlang::expr::*;\n\n"
                                     b"// Keep each reported snippet" + guide)
                    data = data.rstrip() + b"\n"
            if name == "tests/functions/dispatch.rs":
                data = data.replace(b"../../docs/functions/README.md",
                                    b"../../../../vendor/helixexpr/docs/functions/README.md")
            if name.endswith(".md"):
                data = manual_links(name, data, archive_paths)
            path = folder / bundle_root(name) / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    subprocess.run(["rustfmt", "--edition", "2024", "--config-path", ROOT,
                    folder / LIB / "src/lib.rs", folder / TESTS / "tests/functions/dispatch.rs"],
                   check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="update the pinned files")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        snapshot(folder)
        expected = {p.relative_to(folder) for p in folder.rglob("*") if p.is_file()}
        tracked = {Path(p) for p in subprocess.check_output(
            ["git", "ls-files", LIB, TESTS], cwd=ROOT, text=True).splitlines()}
        extra = tracked - expected - {TESTS / "Cargo.toml"}
        if extra:
            raise SystemExit(f"Review files no longer in the release: {sorted(extra)}")
        for path in sorted(expected):
            data = (folder / path).read_bytes()
            target = ROOT / path
            if args.write:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
            elif not target.exists() or target.read_bytes() != data:
                raise SystemExit(f"Snapshot differs from {REV}: {path}")
        print(f"Checked {len(expected)} files against HelixExpr {REV}")


if __name__ == "__main__":
    main()
