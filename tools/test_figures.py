"""Regression checks for SVG canvas metadata used by export tools."""

import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import figures


class PreviewTests(unittest.TestCase):
    def test_only_example_bundles_load_sibling_tables(self):
        with TemporaryDirectory() as tmp, patch.object(figures, "hxs_binary", return_value="hxs"), \
                patch("figures.subprocess.run") as run:
            run.return_value.returncode = 0
            folder = Path(tmp) / "curve"
            folder.mkdir()
            source = folder / "curve.hxs"
            for name in ("curve.hxs", "y.tsv", "x.tsv"):
                (folder / name).touch()
            figures.as_figure(source)
            command = ["hxs", source, "--stdout"]
            self.assertEqual(run.call_args.args[0], command)
            source.with_suffix(".toml").touch()
            figures.as_figure(source)
            self.assertEqual(run.call_args.args[0], command + [
                "--data", folder / "x.tsv", "--data", folder / "y.tsv",
            ])


class CanvasTests(unittest.TestCase):
    def test_root_dimensions_are_independent_of_order_and_children(self):
        self.assertEqual(
            figures.canvas('<svg height="20" width="10"><rect width="3" height="4"/></svg>'),
            (10.0, 20.0),
        )

    def test_viewbox_accepts_whitespace_and_comma_separators(self):
        self.assertEqual(figures.canvas('<svg viewBox="-2, -3, 10, 20"/>'), (10.0, 20.0))

    def test_invalid_metadata_does_not_guess_a_canvas(self):
        for svg in [
            '<svg><rect width="3" height="4"/></svg>',
            '<svg viewBox="0 0 10 20 30"/>',
            '<svg width="0" height="20"/>',
            '<svg width="inf" height="20"/>',
            '<svg viewBox="0 0 nan 20"/>',
            '<rect width="10" height="20"/>',
            '<svg',
        ]:
            with self.subTest(svg=svg), self.assertRaises(SystemExit):
                figures.canvas(svg)


if __name__ == '__main__':
    unittest.main()
