"""Exercise the packaged CLI before publishing a desktop archive."""
from pathlib import Path
import struct
import subprocess
import sys
import tarfile
import tempfile
import zipfile


def check(archive):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        windows = archive.suffix == ".zip"
        name = "hxs.exe" if windows else "hxs"
        exe = root / name
        libraries = ["library/marks.hxs", "library/groups.hxs"]
        (root / "library").mkdir()
        if windows:
            with zipfile.ZipFile(archive) as package:
                exe.write_bytes(package.read(name))
                names = {n.replace("\\", "/"): n for n in package.namelist()}
                for lib in libraries:
                    (root / lib).write_bytes(package.read(names[lib]))
        else:
            with tarfile.open(archive) as package:
                exe.write_bytes(package.extractfile(name).read())
                for lib in libraries:
                    (root / lib).write_bytes(package.extractfile(lib).read())
            exe.chmod(0o755)
        for lib in libraries:
            if (root / lib).read_bytes() != Path(lib).read_bytes():
                raise SystemExit(f"Packaged {lib} differs from source")
        (root / "main.hxs").write_text(
            'import("library/marks.hxs") as @marks;\n'
            'import("library/groups.hxs") as @groups;\n'
            '[[["key","A"],["r",3]]] as @rows;\n'
            'first(@groups:split(@rows,@rows,"key")) as @part;\n'
            'draw @marks:dot("accent",@part:style:r);\n'
            'draw @marks:barred("warm",6,2) | with(at=[30,10]);\n',
            encoding="utf-8",
        )
        subprocess.run([exe, "main.hxs"], cwd=root, check=True)
        svg = (root / "main.svg").read_text(encoding="utf-8")
        if svg.count("<circle ") != 2 or "M 28 -10 L 32 -10" not in svg:
            raise SystemExit("Unexpected output from the packaged marks library")
        source = Path("figures/tree.hxs").resolve()
        target = root / "tree.png"
        subprocess.run([exe, source, "-o", target], cwd=root, check=True)
        data = target.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or struct.unpack(">II", data[16:24]) != (489, 628):
            raise SystemExit("Unexpected tree PNG signature or dimensions")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
