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
        if windows:
            with zipfile.ZipFile(archive) as package:
                exe.write_bytes(package.read(name))
        else:
            with tarfile.open(archive) as package:
                exe.write_bytes(package.extractfile(name).read())
            exe.chmod(0o755)
        source = Path("figures/tree.hxs").resolve()
        target = root / "tree.png"
        subprocess.run([exe, source, "-o", target], cwd=root, check=True)
        data = target.read_bytes()
        if not data.startswith(b"\x89PNG\r\n\x1a\n") or struct.unpack(">II", data[16:24]) != (489, 628):
            raise SystemExit("Unexpected tree PNG signature or dimensions")


if __name__ == "__main__":
    check(Path(sys.argv[1]))
