"""Check the font and drawing notices bundled with the two compilers."""
from pathlib import Path
import unittest

import math_notices
from locked_packages import ROOT, ir_source, metadata, registry_package


class NoticeTests(unittest.TestCase):
    def test_drawing_licenses(self):
        graph = metadata()
        ir = ir_source(graph)
        geometry = Path(registry_package(graph, "helixdraw-geometry")["manifest_path"]).parent
        fonts = ir / "assets/fonts"
        licenses = [ir / name for name in ("LICENSE", "NOTICE", "LICENSE-KaTeX", "LICENSE-RaTeX")]
        licenses.append(geometry / "LICENSE")
        licenses.extend(fonts.glob("OFL-*.txt"))
        licenses.extend([fonts / "math/OFL.txt", fonts / "math/FONT_NOTICE.txt"])
        for manifest in [ROOT / "Cargo.toml", ROOT / "skills/helixlang/maintain/wasm/Cargo.toml"]:
            with self.subTest(manifest=manifest):
                bundle = math_notices.notices(manifest)
                for path in licenses:
                    self.assertTrue(path.read_bytes() in bundle, f"Missing {path}")
