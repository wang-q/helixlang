"""Exercise the packaged CLI before publishing a desktop archive."""
from pathlib import Path
import math_notices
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
        if windows:
            with zipfile.ZipFile(archive) as package:
                if sorted(package.namelist()) != sorted([name, math_notices.NAME]) or package.read(math_notices.NAME) != math_notices.notices():
                    raise SystemExit(f"Expected {name} and math notices in {archive}")
                exe.write_bytes(package.read(name))
        else:
            with tarfile.open(archive) as package:
                if sorted(package.getnames()) != sorted([name, math_notices.NAME]) or package.extractfile(math_notices.NAME).read() != math_notices.notices():
                    raise SystemExit(f"Expected {name} and math notices in {archive}")
                member = package.getmember(name)
                if not member.isfile() or not member.mode & 0o111:
                    raise SystemExit(f"Expected an executable file in {archive}")
                exe.write_bytes(package.extractfile(name).read())
            exe.chmod(0o755)
        (root / "main.hxs").write_text(
            'import("plot.hxs") as @plot;\n'
            '@plot:data:rows(["key","r"],[["A",3]]) as @rows;\n'
            'first(@plot:data:split(@rows,@rows,"key")) as @part;\n'
            'draw @plot:geom:dot("accent",@part:style:r);\n'
            'draw @plot:geom:barred("warm",6,2) | with(at=[30,10]);\n'
            '@plot:data:runs([[40,0],[43,4],null],p => not is_null(@p)) as [@path];\n'
            'draw @plot:geom:trail(@path,[2,6],"accent");\n'
            '@plot:position:stack_area([options(x=[0,1,2],y=[1,2,1])]) as [@band];\n'
            'draw chart([60,0],[140,60]) | area(@band);\n',
            encoding="utf-8",
        )
        subprocess.run([exe, "main.hxs"], cwd=root, check=True)
        svg = (root / "main.svg").read_text(encoding="utf-8")
        if (svg.count("<circle ") != 4 or ' r="3"' not in svg or ' r="6"' not in svg
                or "M 28 -10 L 32 -10" not in svg or "M 39.2 -0.6 L 40.6 -5.8" not in svg
                or "M 60 -30 L 100 -60 L 140 -30" not in svg):
            raise SystemExit("Unexpected output from the embedded plot library")
        source = Path(__file__).resolve().parents[1] / "figures/tree.hxs"
        target = root / "tree.png"
        subprocess.run([exe, source, "-o", target], cwd=root, check=True)
        data = target.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or struct.unpack(">II", data[16:24]) != (489, 628):
            raise SystemExit("Unexpected tree PNG signature or dimensions")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
