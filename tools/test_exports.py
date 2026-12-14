"""Destination checks must run before export engines or writes."""

from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import contextlib
import io
from unittest.mock import patch

import svg2pdf
import svg2png
import preview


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
