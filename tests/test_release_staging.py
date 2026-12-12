import importlib.util
from pathlib import Path
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('stage_release', Path(__file__).resolve().parents[1] / 'scripts/stage-release.py')
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

class ReleaseStagingTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.src, self.dst = self.root/'artifacts', self.root/'out'
        for folder, names in {
            'dropsort-windows-x64':['DropSort_0.2.0_x64-setup.exe'],
            'dropsort-macos-apple-silicon':['DropSort_0.2.0_aarch64.dmg'],
            'dropsort-macos-intel':['DropSort_0.2.0_x64.dmg'],
            'dropsort-linux-x64':['DropSort_0.2.0_amd64.deb','DropSort_0.2.0_amd64.AppImage'],
        }.items():
            d=self.src/folder/'bundle'; d.mkdir(parents=True)
            for n in names: (d/n).write_bytes(b'installer')
    def test_stages_every_platform_and_checksums(self):
        self.assertEqual(len(module.stage(self.src,self.dst,'v0.2.0','0.2.0')),5)
        self.assertEqual(len((self.dst/'SHA256SUMS.txt').read_text().splitlines()),5)
    def test_rejects_missing_artifact(self):
        (self.src/'dropsort-windows-x64'/'bundle'/'DropSort_0.2.0_x64-setup.exe').unlink()
        with self.assertRaises(ValueError): module.stage(self.src,self.dst,'v0.2.0','0.2.0')
        self.assertFalse(self.dst.exists())
    def test_rejects_version_mismatch(self):
        with self.assertRaises(ValueError): module.stage(self.src,self.dst,'v9.9.9','0.2.0')
    def test_rejects_ambiguous_matches(self):
        (self.src/'dropsort-windows-x64'/'bundle'/'DropSort_other_setup.exe').write_bytes(b'duplicate')
        with self.assertRaises(ValueError): module.stage(self.src,self.dst,'v0.2.0','0.2.0')

if __name__=='__main__': unittest.main()
