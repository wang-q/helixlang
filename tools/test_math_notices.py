"""Check the font and drawing notices bundled with the two compilers."""
import unittest

import math_notices
from locked_packages import ROOT, metadata, registry_source


class NoticeTests(unittest.TestCase):
    def test_drawing_licenses(self):
        graph = metadata()
        ir = registry_source(graph, "helixdraw-ir")
        geometry = registry_source(graph, "helixdraw-geometry")
        typeset = registry_source(graph, "helixdraw-typeset")
        render = registry_source(graph, "helixdraw-render")
        fonts = ir / "assets/fonts"
        licenses = [geometry / "LICENSE"]
        for package in (ir, typeset, render):
            for name in ("LICENSE", "NOTICE", "LICENSE-KaTeX", "LICENSE-RaTeX"):
                licenses.append(package / name)
        licenses.extend(fonts.glob("OFL-*.txt"))
        licenses.extend([fonts / "math/OFL.txt", fonts / "math/FONT_NOTICE.txt"])
        for manifest in [ROOT / "Cargo.toml", ROOT / "skills/helixlang/maintain/wasm/Cargo.toml"]:
            with self.subTest(manifest=manifest):
                bundle = math_notices.notices(manifest)
                for path in licenses:
                    self.assertTrue(path.read_bytes() in bundle, f"Missing {path}")
