"""Exercise gallery selection, isolated compilation and comparisons on small inputs."""

from copy import deepcopy
from hashlib import sha256
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

import profile_gallery as profile


SVG = b'<svg width="1" height="2"/>\n'
REPORT = (
    "Expression work for main.hxs: budgets=1 charged=42 unattributed=2\n"
    "  std:plot.hxs:2:1  visits=1 exclusive=40 inclusive=40\n"
)


class GalleryProfiles(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.docs = Path(tmp.name) / "docs"
        charts = self.docs / "charts"
        (charts / "zones").mkdir(parents=True)
        (charts / "README.md").write_bytes(b"[Z](zones.md)\n[A](alpha.md)\n")
        self.table = charts / "zones/shared.tsv"
        self.table.write_bytes("name\n上海\n".encode())
        self.alpha = charts / "alpha.md"
        for name, marker in [("zones", "shared"), ("alpha", "zones/shared")]:
            (charts / (name + ".md")).write_bytes((
                f"# {name}\n## Sample\n<!-- data {marker} -->\n"
                f"```hxs\nimport('plot.hxs') as @plot;\ndraw text([0,0],'{name}');\n```\n"
                "<!-- fig pair -->\n"
                "```hxs\n// import('plot.hxs')\ndraw text([0,0],'import');\n```\n<!-- fig plain -->\n"
            ).encode())
        self.baseline = {(f"charts/{name}.md", "pair"): (1, 2, sha256(SVG).hexdigest())
                         for name in ("alpha", "zones")}

    def measure(self, report=REPORT, output=SVG, status=0):
        compiler = [sys.executable, "-c", f"""
from pathlib import Path
import sys
assert sys.argv[1:] == ['main.hxs', '--work-limit', '1000000', '--profile', '-o', 'out.svg',
                        '--data', 'shared.tsv']
assert sorted(p.name for p in Path.cwd().iterdir()) == ['main.hxs', 'shared.tsv']
assert Path('shared.tsv').read_bytes() == {self.table.read_bytes() if self.table.exists() else None!r}
svg = {output!r}
if svg is not None:
    Path('out.svg').write_bytes(svg)
sys.stderr.write({report!r})
sys.exit({status})
"""]
        return profile.measure(self.docs, self.baseline, compiler)

    def test_two_chapters_with_the_same_label_and_a_shared_table(self):
        rows = self.measure()
        self.assertEqual(rows, self.measure())
        self.assertEqual([r["id"] for r in rows], ["alpha-01", "zones-01"])
        first, second = rows
        self.assertEqual(first["file"], "charts/alpha.md")
        self.assertEqual(first["label"], "pair")
        self.assertEqual(first["table"], "charts/zones/shared.tsv")
        self.assertEqual(first["tables"], {"shared": sha256(self.table.read_bytes()).hexdigest()})
        self.assertEqual(first["tables"], second["tables"])
        self.assertNotEqual(first["code_sha256"], second["code_sha256"])
        self.assertEqual(first["svg_sha256"], sha256(SVG).hexdigest())
        self.assertEqual((first["budgets"], first["charged"], first["unattributed"]), (1, 42, 2))

    def test_profile_requires_one_complete_report_and_the_bundled_library(self):
        for report in ("", REPORT * 2, REPORT.replace("unattributed=2", ""),
                       REPORT.replace("std:plot.hxs", "./plot.hxs"), REPORT.replace("42", "41")):
            with self.subTest(report=report), self.assertRaisesRegex(ValueError, "alpha-01.*alpha.md"):
                self.measure(report=report)

    def test_missing_and_changed_output_or_compilation_error_stop_the_run(self):
        for config, reason in [
            ({"output": None}, "out.svg"),
            ({"output": SVG.rstrip()}, "SVG"),
            ({"status": 1, "report": "work limit exceeded"}, "work limit"),
        ]:
            with self.subTest(reason=reason), self.assertRaisesRegex(ValueError, f"alpha-01.*{reason}"):
                self.measure(**config)
        del self.baseline["charts/zones.md", "pair"]
        with self.assertRaisesRegex(ValueError, "zones-01.*baseline"):
            self.measure()

    def test_budget_failure_keeps_the_diagnostic_without_all_the_cost_sites(self):
        diagnostic = "main.hxs:3:1  Expression work budget exhausted"
        with self.assertRaises(ValueError) as failure:
            self.measure(status=1, report=REPORT + diagnostic)
        self.assertIn("alpha-01", str(failure.exception))
        self.assertIn(diagnostic, str(failure.exception))
        self.assertNotIn("exclusive=", str(failure.exception))

    def test_missing_shared_table_and_empty_import_selection(self):
        self.table.unlink()
        with self.assertRaisesRegex(ValueError, "alpha-01.*shared.tsv"):
            self.measure()
        self.table.write_bytes(b"x\n1\n")
        for name in ("alpha", "zones"):
            path = self.alpha.with_name(name + ".md")
            path.write_bytes(path.read_bytes().replace(b"import(", b"// import("))
        with self.assertRaisesRegex(ValueError, "No .*import"):
            self.measure()
        with self.assertRaisesRegex(ValueError, "No gallery"):
            profile.measure(self.docs / "empty", {}, [])

    def test_only_matching_inputs_count_towards_the_work_delta(self):
        before = {"work_limit": 1000000, "figures": self.measure()}
        self.alpha.write_bytes(self.alpha.read_bytes().replace(b"'alpha'", b"'new'"))
        report = REPORT.replace("charged=42", "charged=44").replace("unattributed=2", "unattributed=4")
        after = {"work_limit": 1000000, "figures": self.measure(report)}
        diff = profile.compare(before, after)
        self.assertEqual(diff["code_changed"], ["alpha-01"])
        self.assertEqual(diff["work_changed"], ["zones-01"])
        self.assertEqual(diff["same_inputs"], {"count": 1, "before": 42, "after": 44})
        self.assertEqual(diff["after"]["charts_topics"]["median"], 44)
        self.table.write_bytes(b"name\nLA\n")
        after["figures"] = self.measure()
        diff = profile.compare(before, after)
        self.assertEqual(diff["tables_changed"], ["alpha-01", "zones-01"])
        self.assertEqual(diff["same_inputs"]["count"], 0)

    def test_a_new_figure_must_also_have_complete_work_totals(self):
        before = {"work_limit": 1000000, "figures": self.measure()}
        after = deepcopy(before)
        after["figures"][0]["id"] = "new-02"
        del after["figures"][0]["unattributed"]
        with self.assertRaisesRegex(ValueError, "new-02.*unattributed"):
            profile.compare(before, after)

    def test_comparison_tracks_moved_new_and_removed_figures_and_svg_changes(self):
        before = {"work_limit": 1000000, "figures": self.measure()}
        after = deepcopy(before)
        after["figures"][0].update(file="spec/scopes.md", label="renamed", svg_sha256="0" * 64)
        after["figures"][1]["id"] = "new-01"
        diff = profile.compare(before, after)
        self.assertEqual(diff["moved"], ["alpha-01"])
        self.assertEqual(diff["added"], ["new-01"])
        self.assertEqual(diff["removed"], ["zones-01"])
        self.assertEqual(diff["svg_changed"], ["alpha-01"])
        self.assertEqual(diff["after"]["spec"]["count"], 1)
        self.assertEqual(diff["after"]["charts_topics"]["count"], 1)
        after["figures"].append(after["figures"][0])
        with self.assertRaisesRegex(ValueError, "Duplicate.*alpha-01"):
            profile.compare(before, after)
        after["work_limit"] = 1
        with self.assertRaisesRegex(ValueError, "limit"):
            profile.compare(before, after)
