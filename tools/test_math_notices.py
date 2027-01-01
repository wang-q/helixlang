"""Check the font and drawing notices bundled with the two compilers."""
import unittest

import math_notices
from locked_packages import ROOT, ir_source, metadata


class NoticeTests(unittest.TestCase):
    def test_drawing_licenses(self):
        ir = ir_source(metadata())
        fonts = ir / "assets/fonts"
        licenses = [ir / name for name in ("LICENSE", "NOTICE", "LICENSE-KaTeX", "LICENSE-RaTeX")]
        licenses.extend(fonts.glob("OFL-*.txt"))
        licenses.extend([fonts / "math/OFL.txt", fonts / "math/FONT_NOTICE.txt"])
        for manifest in [ROOT / "Cargo.toml", ROOT / "skills/helixlang/maintain/wasm/Cargo.toml"]:
            with self.subTest(manifest=manifest):
                bundle = math_notices.notices(manifest)
                for path in licenses:
                    self.assertTrue(path.read_bytes() in bundle, f"Missing {path.relative_to(ir)}")
