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

    def test_partial_output_with_nonzero_exit_is_not_success(self):
        for module in (paper, resvg, svgpdf):
            with self.subTest(engine=module.__name__), TemporaryDirectory() as directory:
                root = Path(directory)
                source, target = root / 'in.svg', root / 'out.bin'
                source.write_text('<svg/>')

                def fail(*args, **kwargs):
                    target.write_bytes(b'partial output')
                    return subprocess.CompletedProcess([], 1, '', 'failed')

                with patch.object(module.subprocess, 'run', side_effect=fail):
                    if module is paper:
                        result = paper.print_page(source, target, 'browser')
                    elif module is resvg:
                        result = resvg.render(source, target, 10, 10, 'resvg')
                    else:
                        result = svgpdf.render(source, target, 'svgpdf')
                self.assertFalse(result)


if __name__ == '__main__':
    unittest.main()
