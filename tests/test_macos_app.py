import contextlib
import importlib.util
import io
from pathlib import Path
import plistlib
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("macos_app", ROOT / "scripts/macos_app.py")
macos_app = importlib.util.module_from_spec(spec)
spec.loader.exec_module(macos_app)


class MacosAppTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.exe = self.root / "deckstride"
        self.exe.write_bytes(b"\xcf\xfa\xed\xfe binary")

    def test_bundle_layout_plist_and_icon(self):
        icns = self.root / "Deckstride.icns"
        icns.write_bytes(b"icns")
        app = macos_app.build_app(self.exe, "1.2.3", self.root / "out", icns)
        self.assertEqual(app.name, "Deckstride.app")
        binary = app / "Contents/MacOS/deckstride"
        self.assertEqual(binary.read_bytes(), self.exe.read_bytes())
        self.assertTrue(binary.stat().st_mode & 0o111)
        self.assertEqual((app / "Contents/Resources/Deckstride.icns").read_bytes(), b"icns")
        self.assertEqual((app / "Contents/PkgInfo").read_text(), "APPL????")
        info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
        self.assertEqual(info["CFBundleExecutable"], "deckstride")
        self.assertEqual(info["CFBundleShortVersionString"], "1.2.3")
        self.assertEqual(info["CFBundleIconFile"], "Deckstride")
        self.assertEqual(info["LSMinimumSystemVersion"], "13.0")
        self.assertIs(info["NSHighResolutionCapable"], True)

    def test_rebuild_replaces_stale_bundle_and_omits_missing_icon(self):
        out = self.root / "out"
        first = macos_app.build_app(self.exe, "1.0.0", out, self.exe)
        stale = first / "Contents/Resources/stale"
        stale.write_text("old")
        app = macos_app.build_app(self.exe, "1.0.1", out, bundle_id="org.example.test")
        self.assertFalse(stale.exists())
        self.assertFalse((app / "Contents/Resources").exists())
        info = plistlib.loads((app / "Contents/Info.plist").read_bytes())
        self.assertNotIn("CFBundleIconFile", info)
        self.assertEqual(info["CFBundleIdentifier"], "org.example.test")

    def test_invalid_input_is_rejected_without_bundle(self):
        for version in ("v1.2.3", "1.2", "1.2.3-rc.1", ""):
            with self.subTest(version=version), self.assertRaises(ValueError):
                macos_app.info_plist(version)
        out = self.root / "out"
        with contextlib.redirect_stderr(io.StringIO()) as err:
            code = macos_app.main([str(self.root / "missing"), "--version", "1.0.0",
                                   "--output", str(out)])
        self.assertEqual(code, 2)
        self.assertIn("executable not found", err.getvalue())
        self.assertFalse((out / "Deckstride.app").exists())
        with contextlib.redirect_stdout(io.StringIO()) as printed:
            code = macos_app.main([str(self.exe), "--version", "2.0.0", "--output", str(out)])
        self.assertEqual(code, 0)
        self.assertTrue(printed.getvalue().strip().endswith("Deckstride.app"))


if __name__ == "__main__":
    unittest.main()
