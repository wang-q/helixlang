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
