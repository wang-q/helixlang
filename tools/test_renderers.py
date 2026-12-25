"""Export success must belong to the current successful process."""

from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess
import unittest
from unittest.mock import patch

import shot
import paper
import resvg
import svgpdf


class RendererTests(unittest.TestCase):
    @patch('sys.platform', 'linux')
    @patch('shot.BROWSERS', [])
    @patch('shot.shutil.which', side_effect=lambda name: '/bin/flatpak' if name == 'flatpak' else None)
    @patch('shot.subprocess.run')
    def test_flatpak_edge_is_a_fallback_only_when_installed(self, run, which):
        self.assertEqual(shot.find('custom'), 'custom')
        run.assert_not_called()
        run.return_value.returncode = 1
        self.assertIsNone(shot.find())
        run.return_value.returncode = 0
        self.assertEqual(shot.find(), 'com.microsoft.Edge')
        which.side_effect = lambda name: '/bin/edge' if name == 'microsoft-edge-stable' else None
        self.assertEqual(shot.find(), '/bin/edge')

    def test_flatpak_exports_share_only_input_and_scratch(self):
        with TemporaryDirectory() as directory:
            root = Path(directory).resolve()
            source = root / 'input file.svg'
            source.write_text('<svg/>')
            for render in (lambda: shot.capture(source, root / 'out.png', 10, 10, exe='com.microsoft.Edge'),
                           lambda: paper.print_page(source, root / 'out.pdf', 'com.microsoft.Edge')):
                with patch('shot.subprocess.run', return_value=subprocess.CompletedProcess([], 1, '', '')) as run:
                    self.assertFalse(render())
                cmd = run.call_args.args[0]
                self.assertEqual(cmd[:2], ['flatpak', 'run'])
                grants = cmd[2:cmd.index('com.microsoft.Edge')]
                self.assertIn(f'--filesystem={source}:ro', grants)
                self.assertEqual(len(grants), 2)
                profile = next(a.split('=', 1)[1] for a in cmd if a.startswith('--user-data-dir='))
                self.assertIn(f'--filesystem={Path(profile).parent}', grants)
                self.assertNotEqual(Path(profile).parent, root)


    def test_executable_start_failure_is_reported(self):
        for module in (shot, paper, resvg, svgpdf):
            with self.subTest(engine=module.__name__), TemporaryDirectory() as directory:
                root = Path(directory)
                source, target = root / 'in.svg', root / 'out.bin'
                source.write_text('<svg/>')
                with patch.object(module.subprocess, 'run', side_effect=FileNotFoundError('missing executable')), patch('sys.stderr') as stderr:
                    if module is shot:
                        result = shot.capture(source, target, 10, 10, exe='missing')
                    elif module is paper:
                        result = paper.print_page(source, target, 'missing')
                    elif module is resvg:
                        result = resvg.render(source, target, 10, 10, 'missing')
                    else:
                        result = svgpdf.render(source, target, 'missing')
                self.assertFalse(result)
                self.assertIn('无法启动', ''.join(call.args[0] for call in stderr.write.call_args_list))
                self.assertEqual(list(root.iterdir()), [source])

    def test_old_screenshot_is_not_success_and_survives_failure(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            source, target = root / 'in.svg', root / 'out.png'
            source.write_text('<svg/>')
            target.write_bytes(b'previous image')
            with patch.object(shot.subprocess, 'run', return_value=subprocess.CompletedProcess([], 1, '', 'failed')):
                self.assertFalse(shot.capture(source, target, 10, 10, exe='browser'))
            self.assertEqual(target.read_bytes(), b'previous image')

    def test_new_screenshot_replaces_old_only_when_nonempty(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            source, target = root / 'in.svg', root / 'out.png'
            source.write_text('<svg/>')
            target.write_bytes(b'old')
            for data in (b'', b'new'):
                def render(command, **kwargs):
                    output = next(arg.split('=', 1)[1] for arg in command if arg.startswith('--screenshot='))
                    Path(output).write_bytes(data)
                    return subprocess.CompletedProcess(command, 0, '', '')
                with patch.object(shot.subprocess, 'run', side_effect=render):
                    self.assertEqual(shot.capture(source, target, 10, 10, exe='browser'), bool(data))
                self.assertEqual(target.read_bytes(), data or b'old')
            self.assertEqual(sorted(path.name for path in root.iterdir()), ['in.svg', 'out.png'])

    def test_exports_replace_old_output_only_on_success(self):
        for module in (paper, resvg, svgpdf):
            for mode in ('startup', 'failed', 'empty', 'missing-font', 'success'):
                with self.subTest(engine=module.__name__, mode=mode), TemporaryDirectory() as directory:
                    root = Path(directory)
                    source, target = root / 'in.svg', root / 'out.bin'
                    source.write_text('<svg/>')
                    target.write_bytes(b'old')

                    def render(command, **kwargs):
                        if mode == 'startup':
                            raise PermissionError('not executable')
                        output = (next(arg.split('=', 1)[1] for arg in command if arg.startswith('--print-to-pdf='))
                                  if module is paper else command[-1])
                        Path(output).write_bytes(b'' if mode == 'empty' else b'new')
                        error = 'No match for font' if mode == 'missing-font' else ''
                        code = 1 if mode == 'failed' or (module is paper and error) else 0
                        return subprocess.CompletedProcess(command, code, '', error)

                    with patch.object(module.subprocess, 'run', side_effect=render), patch('sys.stderr'):
                        if module is paper:
                            result = paper.print_page(source, target, 'browser')
                        elif module is resvg:
                            result = resvg.render(source, target, 10, 10, 'resvg')
                        else:
                            result = svgpdf.render(source, target, 'svgpdf')
                    self.assertEqual(result, mode == 'success')
                    self.assertEqual(target.read_bytes(), b'new' if result else b'old')
                    self.assertEqual(sorted(path.name for path in root.iterdir()), ['in.svg', 'out.bin'])


if __name__ == '__main__':
    unittest.main()
