"""Check the streaming input for the grouped numeric scatter example."""

import io
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "examples"))
from grouped_grid import split_grid


class GridTests(unittest.TestCase):
    def test_interleaved_rows_keep_order_and_duplicates(self):
        source = io.StringIO(
            "part\tx\ty\nleft\t3\t0\nmiddle\t1\t0\nleft\t0\t0\n"
            "right\t2\t0\nleft\t3\t0"
        )
        with tempfile.TemporaryDirectory() as directory:
            paths = split_grid(source, Path(directory))
            self.assertEqual(
                {p.stem: p.read_bytes() for p in paths},
                {"left": b"x\ty\n3\t0\n0\t0\n3\t0\n",
                 "middle": b"x\ty\n1\t0\n", "right": b"x\ty\n2\t0\n"},
            )

    def test_bad_input(self):
        for text, reason in [
            ("x\ty\tpart\n", "line 1"),
            ("part\tx\ty\nleft\t1\n", "line 2"),
            ("part\tx\ty\nleft\t1\t0\n../other\t1\t1\n", "line 3"),
            ("part\tx\ty\nleft\t1\t0\nmiddle\tbad\t0\n", "line 3.*x"),
            ("part\tx\ty\nleft\t1\t1e999\n", "line 2.*y"),
            ("part\tx\ty\nleft\t1e-999\t0\n", "line 2.*x"),
            ("part\tx\ty\nleft\t#1\t0\n", "line 2.*x"),
            ("part\tx\ty\nleft\t1\t0\n", "missing.*middle.*right"),
        ]:
            with self.subTest(text=text), tempfile.TemporaryDirectory() as directory:
                with self.assertRaisesRegex(ValueError, reason):
                    split_grid(io.StringIO(text), Path(directory))


class GridCliTests(unittest.TestCase):
    data = (b"part\tx\ty\r\nleft\t30\t40\r\nmiddle\t50\t60\r\n"
            b"right\t70\t80\r\nleft\t10\t20\r\n")

    @classmethod
    def setUpClass(cls):
        subprocess.run(["cargo", "build", "--locked", "--bin", "hxs"], cwd=ROOT, check=True)

    def setUp(self):
        tmp = tempfile.TemporaryDirectory(prefix="grid test ")
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.scratch = self.root / "scratch"
        self.scratch.mkdir()
        self.env = dict(os.environ, PYTHONIOENCODING="ascii",
                        PATH=str(ROOT / "target/debug") + os.pathsep + os.environ["PATH"],
                        TMPDIR=str(self.scratch), TEMP=str(self.scratch), TMP=str(self.scratch))
        doc = (ROOT / "docs/INTEGRATIONS.md").read_text(encoding="utf-8")
        entry = doc.split("### 分组绘制数值表\n")[1].split("```hxs\n")[1].split("\n```")[0]
        (self.root / "main.hxs").write_text(entry, encoding="utf-8")

    def render(self, data):
        result = subprocess.run(
            [sys.executable, ROOT / "examples/grouped_grid.py", "main.hxs", "grid.png"],
            cwd=self.root, env=self.env, input=data, capture_output=True,
        )
        self.assertEqual(list(self.scratch.iterdir()), [])
        return result

    def test_utf8_pipe_matches_explicit_series(self):
        result = self.render(b"\xef\xbb\xbf" + self.data)
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.root / "direct.hxs").write_text(
            """draw chart([0,0],[1000,1000],x_axis=options(min=0,max=999),
                y_axis=options(min=0,max=999))
                | scatter(x=[50],y=[60],stroke="warm")
                | scatter(x=[30,10],y=[40,20],stroke="accent")
                | scatter(x=[70],y=[80],stroke="accent");""", encoding="utf-8")
        subprocess.run([ROOT / "target/debug/hxs", "direct.hxs", "-o", "direct.png"],
                       cwd=self.root, env=self.env, check=True)
        self.assertEqual((self.root / "grid.png").read_bytes(),
                         (self.root / "direct.png").read_bytes())

    def test_combined_limit_stops_before_later_bad_rows(self):
        # The fixture starts with four rows spread across all three tables.
        data = self.data + b"left\t1\t2\n" * 999_997 + b"bad row\n"
        result = self.render(data)
        self.assertEqual(result.returncode, 2)
        self.assertIn(b"line 1000002: numeric scatter tables exceed 1000000 rows", result.stderr)
        self.assertFalse((self.root / "grid.png").exists())

    def test_input_and_compiler_failures(self):
        result = self.render(self.data + b"left\tbad\t1\n")
        self.assertEqual(result.returncode, 2)
        self.assertIn(b"line 6: invalid x", result.stderr)
        entry = self.root / "main.hxs"
        local = entry.read_text(encoding="utf-8").replace('"groups.hxs"', '"./groups.hxs"')
        entry.write_text(local, encoding="utf-8")
        result = self.render(self.data)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"groups.hxs", result.stderr)
        self.assertFalse((self.root / "grid.png").exists())


if __name__ == "__main__":
    unittest.main()
