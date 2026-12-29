"""Check the release checks without invoking Cargo or rebuilding the site."""

from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
import json
import os
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import quality_baseline as quality


def python(code):
    return [sys.executable, "-c", code]


class QualityTests(unittest.TestCase):
    def test_complete_checks_run_each_configuration_once(self):
        py = sys.executable
        self.assertEqual(quality.COMMANDS, [
            ["cargo", "fmt", "--all", "--check"],
            ["cargo", "clippy", "--locked", "--workspace", "--all-targets", "--", "-D", "warnings"],
            ["cargo", "test", "--locked", "--workspace"],
            ["cargo", "test", "--locked", "--workspace", "--no-default-features"],
            ["cargo", "test", "--locked", "--workspace", "--no-default-features", "--features", "png"],
            ["cargo", "test", "--locked", "-p", "helixlang", "--example", "grouped"],
            [py, "tools/check_features.py"],
            [py, "-m", "unittest", "discover", "-s", "tools", "-p", "test_*.py", "-v"],
            [py, "skills/helixlang/maintain/extract.py", "--check"],
            [py, "tools/pages.py"],
            [py, "tools/gallery.py", "--check"],
        ])

    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.output = self.root / "out/quality-baseline.json"
        self.console = StringIO()

    def run_checks(self, commands, probes=None, timeout=10):
        with patch.multiple(quality, ROOT=self.root, COMMANDS=commands, PROBES=probes or {},
                            TIMEOUT_SECONDS=timeout), redirect_stdout(self.console), redirect_stderr(self.console):
            status = quality.main()
        report = json.loads(self.output.read_text(encoding="utf-8"))
        self.assertEqual(status, 0 if report["ok"] else 1)
        self.assertGreaterEqual(report["seconds"], 0)
        return report

    def test_working_copy_logs_and_all_test_results(self):
        result = "test result: ok. {} passed; 0 failed; {} ignored; 0 measured; 0 filtered out; finished in 0.3s"
        command = python(
            "import os; assert 'HXS_FILL' not in os.environ; "
            + "; ".join(f"print({result.format(n, i)!r})" for n, i in [(2, 1), (7, 0), (0, 0)])
        )
        with patch.dict(os.environ, HXS_FILL="1", CARGO_BUILD_JOBS="4", PRIVATE_VALUE="do-not-log"):
            report = self.run_checks([command], {"commit": python("print('abc')"),
                                                  "dirty": python("print(' M docs/one.md')")})
        self.assertTrue(report["ok"])
        self.assertEqual(report["commit"], "abc")
        self.assertIs(report["dirty"], True)
        self.assertEqual(report["options"]["CARGO_BUILD_JOBS"], "4")
        self.assertNotIn("do-not-log", self.output.read_text(encoding="utf-8"))
        step = report["commands"][-1]
        self.assertEqual(step["argv"], command)
        self.assertEqual(step["cwd"], str(self.root))
        self.assertEqual(step["status"], "passed")
        self.assertEqual(step["exit_code"], 0)
        self.assertEqual(step["tests"], {"passed": 9, "failed": 0, "ignored": 1})
        self.assertIn("9 passed", self.console.getvalue())
        self.assertIn("7 passed", (self.root / step["log"]).read_text(encoding="utf-8"))

    def test_skipped_python_checks_are_visible(self):
        step = self.run_checks([python(
            "print(\"test_one ... skipped 'requires example'\\nRan 3 tests in 0.1s\\n\\nOK (skipped=1)\")"
        )])["commands"][0]
        self.assertEqual(step["tests"], {"run": 3, "skipped": 1})
        self.assertIn("1 skipped", self.console.getvalue())
        self.assertIn("requires example", (self.root / step["log"]).read_text(encoding="utf-8"))

    def test_failure_keeps_complete_output_and_stops_at_the_failed_step(self):
        done = python("print('ready')")
        previous = self.run_checks([done, done, done])
        failure = python("import sys; print('first' + 'x'*12000, flush=True); sys.exit('last')")
        later = python("open('unwanted', 'w').close()")
        report = self.run_checks([done, failure, later])
        self.assertFalse(report["ok"])
        self.assertEqual([s["status"] for s in report["commands"]], ["passed", "failed", "not_run"])
        _, step, skipped = report["commands"]
        self.assertEqual(step["exit_code"], 1)
        self.assertIn("last", step["output_tail"])
        self.assertLess(len(step["output_tail"]), 10000)
        self.assertNotEqual(step["log"], previous["commands"][1]["log"])
        self.assertIn("first", (self.root / step["log"]).read_text(encoding="utf-8"))
        self.assertNotIn("log", skipped)
        self.assertFalse((self.root / "unwanted").exists())
        self.assertIn(step["log"], self.console.getvalue())

    def test_timeout_preserves_stderr(self):
        command = python("import sys, time; print('waiting', file=sys.stderr, flush=True); time.sleep(15)")
        report = self.run_checks([command, python("pass")], timeout=0.5)
        self.assertFalse(report["ok"])
        failed, skipped = report["commands"]
        self.assertEqual(failed["status"], "timeout")
        self.assertIn("waiting", failed["output_tail"])
        self.assertEqual(skipped["status"], "not_run")

    def test_missing_metadata_tool_replaces_an_old_success_report(self):
        self.run_checks([python("pass")])
        missing = [str(self.root / "missing-tool"), "--version"]
        report = self.run_checks([python("pass")], {"node": missing})
        self.assertFalse(report["ok"])
        step, skipped = report["commands"]
        self.assertEqual(step["argv"], missing)
        self.assertEqual(step["status"], "missing")
        self.assertIn("missing-tool", step["output_tail"])
        self.assertTrue((self.root / step["log"]).is_file())
        self.assertEqual(skipped["status"], "not_run")
