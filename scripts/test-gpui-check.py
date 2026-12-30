"""Exercise the verifier on a disposable package. No network or real overrides."""
import hashlib
import io
from pathlib import Path
import runpy
import tarfile
import tempfile
import unittest

verify = runpy.run_path(str(Path(__file__).with_name("check-gpui.py")))["verify"]


class Replay(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.cache = self.root / "cache"
        self.cache.mkdir()
        self.live = self.root / "live"
        self.live.mkdir()
        self.series = self.root / "series"
        (self.series / "sample").mkdir(parents=True)
        self.patch = self.series / "sample/01.patch"
        self.patch.write_bytes(b"--- a/code.rs\n+++ b/code.rs\n@@ -1 +1 @@\n-old\n+new\n")
        self.source = self.cache / "sample-1.crate"
        with tarfile.open(self.source, "w:gz") as archive:
            entry = tarfile.TarInfo("sample-1/code.rs")
            entry.size = 4
            archive.addfile(entry, io.BytesIO(b"old\n"))
        self.record = dict(version="1", sha256=hashlib.sha256(self.source.read_bytes()).hexdigest(),
                           omit=[], changes=["01.patch"])
        (self.live / "code.rs").write_bytes(b"new\r\n")

    def check(self):
        verify("sample", self.record, self.cache, False, self.series, self.live)

    def test_replay_and_retirement(self):
        self.check()
        self.patch.unlink()
        self.record["changes"].clear()
        with self.assertRaisesRegex(ValueError, "changed file code.rs"):
            self.check()
        self.assertEqual((self.live / "code.rs").read_bytes(), b"new\r\n")
        (self.live / "code.rs").write_bytes(b"old\n")
        self.check()

    def test_missing_or_corrupt_package(self):
        self.source.write_bytes(b"invalid")
        with self.assertRaisesRegex(ValueError, "wrong digest"):
            self.check()
        self.source.unlink()
        with self.assertRaisesRegex(ValueError, "missing package"):
            self.check()

    def test_conflict(self):
        self.patch.write_bytes(self.patch.read_bytes().replace(b"old", b"wrong"))
        with self.assertRaisesRegex(ValueError, "01.patch"):
            self.check()

    def test_inventory(self):
        added = self.live / "extra"
        added.touch()
        with self.assertRaisesRegex(ValueError, "extra file extra"):
            self.check()
        added.unlink()
        (self.live / "code.rs").unlink()
        with self.assertRaisesRegex(ValueError, "missing file code.rs"):
            self.check()


if __name__ == "__main__":
    unittest.main()
