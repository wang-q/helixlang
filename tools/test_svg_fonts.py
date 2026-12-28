"""Browser selection for the embedded SVG font probe."""
import unittest
from unittest.mock import patch

import check_svg_fonts


class BrowserTests(unittest.TestCase):
    @patch("check_svg_fonts.shot.find", return_value="chrome")
    @patch("check_svg_fonts.shutil.which", return_value="/usr/bin/firefox")
    def test_linux_prefers_firefox_when_chrome_is_also_installed(self, which, find):
        with patch("sys.platform", "linux"):
            cmd = check_svg_fonts.browser_command("profile")
        self.assertEqual(cmd, ["/usr/bin/firefox", "--headless", "--no-remote", "--profile", "profile"])
        find.assert_not_called()

    @patch("check_svg_fonts.shot.find", return_value="chrome")
    @patch("check_svg_fonts.shutil.which", return_value=None)
    def test_chrome_remains_available_without_firefox(self, which, find):
        cmd = check_svg_fonts.browser_command("profile")
        self.assertEqual(cmd[0], "chrome")
        self.assertNotIn("--no-sandbox", cmd)


class AdvanceTests(unittest.TestCase):
    def test_selection_and_matching_widths_do_not_rule_out_clipping(self):
        # The text can remain selectable after the first glyph leaves the page.
        row = [["loaded"], "-1000000000", 64.87, -64.87, 0., -60.87, 0.]
        with self.assertRaisesRegex(SystemExit, "outside"):
            check_svg_fonts.check_report(row, "-1000000000", embedded=True)
        row[2:4] = [60.87, -60.87]
        check_svg_fonts.check_report(row, "-1000000000", embedded=True)

    def test_right_edge_and_font_status_are_checked_independently(self):
        row = [[], "0000", 24., 0., 24., 0., 23.]
        with self.assertRaisesRegex(SystemExit, "outside"):
            check_svg_fonts.check_report(row, "0000", embedded=False)
        row[-1] = 24.
        check_svg_fonts.check_report(row, "0000", embedded=False)
        with self.assertRaisesRegex(SystemExit, "font loading"):
            check_svg_fonts.check_report(row, "0000", embedded=True)
