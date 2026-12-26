"""Check the streaming input for the grouped numeric scatter example."""

import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples"))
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


if __name__ == "__main__":
    unittest.main()
