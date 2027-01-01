"""Check that subsetting preserves the text, glyph mapping and advances."""
import base64
import importlib.util
from io import BytesIO, StringIO
from pathlib import Path
import re
import unittest

import subset_svg
from locked_packages import metadata, registry_source


@unittest.skipUnless(importlib.util.find_spec("fontTools"), "requires fontTools")
class SubsetTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.font = registry_source(metadata(), "helixdraw-ir") / "assets/fonts/NotoSansSC-ascii.ttf"

    def setUp(self):
        from fontTools.ttLib import TTFont

        self.original = TTFont(self.font)
        self.data = base64.b64encode(self.font.read_bytes()).decode()
        self.source = (
            '<svg xmlns="http://www.w3.org/2000/svg"><defs><style>'
            '@font-face{font-family:HxsFont0;font-weight:400;font-style:normal;'
            f'src:url(data:font/ttf;base64,{self.data})' + '}'
            '</style></defs><text font-family="HxsFont0">A &amp; B</text>'
            '<g><text font-family="HxsFont0">C</text></g></svg>'
        )

    def test_only_font_bytes_change(self):
        from fontTools.ttLib import TTFont

        source = '<!doctype html><title>X</title>' + self.source
        out = subset_svg.rewrite(source)
        payload = re.search(r"base64,([^)]+)", out)[1]
        self.assertLess(len(payload), len(self.data))
        self.assertEqual(out.replace(payload, self.data), source)
        self.assertEqual(out, subset_svg.rewrite(source))
        font = TTFont(BytesIO(base64.b64decode(payload)))
        self.assertEqual(set(font.getBestCmap()), set(map(ord, "ABC &")))
        for code, glyph in font.getBestCmap().items():
            old = self.original.getBestCmap()[code]
            self.assertEqual(font["hmtx"][glyph], self.original["hmtx"][old])

    def test_rejects_missing_glyph_and_unembedded_text(self):
        for source in [self.source.replace(">C<", ">树<"), "<svg/>",
                       self.source.replace('="HxsFont0"', '="HxsFont1"')]:
            with self.assertRaises(ValueError):
                subset_svg.rewrite(source)

    def test_respects_no_subsetting_flag(self):
        self.original["OS/2"].fsType = 0x0100
        data = BytesIO()
        self.original.save(data)
        blocked = base64.b64encode(data.getvalue()).decode()
        with self.assertRaisesRegex(ValueError, "disallows"):
            subset_svg.rewrite(self.source.replace(self.data, blocked))

    def test_refuses_to_overwrite_source(self):
        import contextlib
        from tempfile import TemporaryDirectory
        from unittest.mock import patch

        with TemporaryDirectory() as directory:
            src = Path(directory) / "test.svg"
            src.write_bytes(self.source.encode())
            with patch("sys.argv", ["subset_svg", str(src), "-o", str(src)]):
                with contextlib.redirect_stderr(StringIO()), self.assertRaises(SystemExit):
                    subset_svg.main()
            self.assertEqual(src.read_bytes(), self.source.encode())

    @unittest.skipUnless(importlib.util.find_spec("brotli"), "requires Brotli")
    def test_woff2_preserves_mapping_and_widths(self):
        from fontTools.ttLib import TTFont

        out = subset_svg.rewrite(self.source, woff2=True)
        payload = re.search(r"font/woff2;base64,([^)]+)", out)[1]
        font = TTFont(BytesIO(base64.b64decode(payload)))
        self.assertEqual(font.flavor, "woff2")
        self.assertEqual(set(font.getBestCmap()), set(map(ord, "ABC &")))
        for code, glyph in font.getBestCmap().items():
            old = self.original.getBestCmap()[code]
            self.assertEqual(font["hmtx"][glyph], self.original["hmtx"][old])
