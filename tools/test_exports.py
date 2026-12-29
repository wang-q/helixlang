"""Destination checks must run before export engines or writes."""

from argparse import Namespace
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import contextlib
import io
from unittest.mock import patch

import svg2pdf
import svg2png
import preview


class MarkdownTests(unittest.TestCase):
    def test_preview_compiles_only_the_selected_source_and_table(self):
        with TemporaryDirectory() as directory:
            md = Path(directory) / "sample.md"
            md.with_suffix("").mkdir()
            table = md.with_suffix("") / "other.tsv"
            table.write_text("x\n1\n", encoding="utf-8")
            md.write_text("```hxs\nskip\n```\n<!-- fig first -->\n"
                          "<!-- data other -->\n```hxs\nuse @other\n```\n<!-- fig next -->\n",
                          encoding="utf-8")
            with patch.object(preview.figures, "compile_example", return_value="<svg/>") as compile:
                cards = preview.collect(Namespace(inputs=[str(md)], only="next"))
            self.assertEqual(cards, [("sample/next", "<svg/>")])
            compile.assert_called_once_with("use @other\n", table)


class DestinationTests(unittest.TestCase):
    def test_conflicting_destinations_are_rejected_before_engine_lookup(self):
        for module in (svg2png, svg2pdf):
            with self.subTest(tool=module.__name__), TemporaryDirectory() as directory:
                root = Path(directory)
                sources = [root / 'a' / 'fig.svg', root / 'b' / 'fig.svg']
                for source in sources:
                    source.parent.mkdir()
                    source.write_text('<svg width="10" height="20"/>')
                out = root / 'out'
                out.mkdir()
                original = sources[0].read_bytes()
                for args in [
                    [str(sources[0]), str(sources[1]), '-o', str(out)],
                    [str(sources[0]), '-o', str(sources[0])],
                ]:
                    with patch('sys.argv', [module.__name__, *args]), patch.object(module.shot, 'find', return_value=None) as find:
                        with self.assertRaisesRegex(SystemExit, '重复|覆盖输入'):
                            module.main()
                        find.assert_not_called()
                    self.assertEqual(sources[0].read_bytes(), original)
                    self.assertEqual(list(out.iterdir()), [])

    def test_fractional_canvas_dimensions_match_engine_arguments(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'fraction.svg'
            source.write_text('<svg width="319.6" height="100.4"/>')
            for engine in ('browser', 'resvg'):
                module = svg2png.shot if engine == 'browser' else svg2png.resvg
                method = 'capture' if engine == 'browser' else 'render'
                output = io.StringIO()
                with patch('sys.argv', ['svg2png', str(source), '--engine', engine]), patch.object(svg2png.figures, 'SCRATCH', root / 'scratch'), patch.object(module, 'find', return_value='engine'), patch.object(module, method, return_value=True) as render, contextlib.redirect_stdout(output):
                    self.assertEqual(svg2png.main(), 0)
                if engine == 'browser':
                    self.assertEqual(render.call_args.args[2:5], (319, 100, 2.0))
                    self.assertIn('视口 319×100 @2x', output.getvalue())
                else:
                    self.assertEqual(render.call_args.args[2:4], (639, 201))
                    self.assertIn('639×201', output.getvalue())

    def test_resvg_reports_minimum_one_pixel(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'tiny.svg'
            source.write_text('<svg width="0.1" height="0.2"/>')
            output = io.StringIO()
            with patch('sys.argv', ['svg2png', str(source), '--engine', 'resvg']), patch.object(svg2png.figures, 'SCRATCH', root / 'scratch'), patch.object(svg2png.resvg, 'find', return_value='resvg'), patch.object(svg2png.resvg, 'render', return_value=True) as render, contextlib.redirect_stdout(output):
                self.assertEqual(svg2png.main(), 0)
            self.assertEqual(render.call_args.args[2:4], (1, 1))
            self.assertIn('1×1', output.getvalue())

    def test_invalid_scales_fail_before_reading_figures(self):
        for module in (svg2png, preview):
            for value in ('0', '-1', 'nan', 'inf'):
                with self.subTest(tool=module.__name__, scale=value):
                    with patch('sys.argv', [module.__name__, 'missing.svg', '--scale', value]), patch.object(module.figures, 'as_figure', side_effect=AssertionError('read too early')) as read:
                        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
                            module.main()
                        self.assertEqual(error.exception.code, 2)
                        read.assert_not_called()


if __name__ == '__main__':
    unittest.main()
