"""Ensure a release check cannot silently skip OCR when dependencies are absent."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().with_name('document_extraction.py')


class OcrGateTest(unittest.TestCase):
    def run_without_tools(self, required):
        with tempfile.TemporaryDirectory() as empty:
            env = {**os.environ, 'PATH': empty}
            if required:
                env['DROPSORT_REQUIRE_OCR'] = '1'
            else:
                env.pop('DROPSORT_REQUIRE_OCR', None)
            return subprocess.run([sys.executable, str(SCRIPT)], env=env, text=True, capture_output=True)

    def test_release_mode_fails_if_tools_missing(self):
        result = self.run_without_tools(True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('FAIL: OCR dependencies unavailable', result.stderr)

    def test_optional_local_mode_reports_skip(self):
        result = self.run_without_tools(False)
        self.assertEqual(result.returncode, 0)
        self.assertIn('SKIP: OCR dependencies unavailable', result.stdout)


if __name__ == '__main__':
    unittest.main()
