import contextlib
import importlib.util
import io
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("release_notes", ROOT / "scripts/github_release_notes.py")
notes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(notes)

TREE = "https://github.com/o/r/blob/v1.2.3.github.rc"
CHANGELOG = """# Changelog

## Unreleased

### 1.2.3

- Fix things; see [CI](development/ci.md#badges) and [site](https://example.com).
- Keep [anchors](#top) and [rooted](/x).

### 1.2.2

- Older.
"""


class ReleaseNotesTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        (self.root / "docs/development/release-notes").mkdir(parents=True)
        (self.root / "docs/changelog.md").write_text(CHANGELOG)

    def test_changelog_section_with_absolute_links_and_footer(self):
        (self.root / "docs/development/release-notes/v1.2.2.md").write_text("previous release")
        text = notes.release_notes(self.root, "1.2.3", TREE, "0123456789abcdef")
        self.assertTrue(text.startswith("- Fix things"))
        self.assertNotIn("Older", text)
        self.assertIn(f"]({TREE}/docs/development/ci.md#badges)", text)
        self.assertIn("](https://example.com)", text)
        self.assertIn("](#top)", text)
        self.assertIn("](/x)", text)
        self.assertIn("Deckstride-macos-universal-v1.2.3.dmg", text)
        self.assertIn("commit `0123456789ab`", text)

    def test_release_notes_file_wins_and_drops_title(self):
        (self.root / "docs/development/release-notes/v1.2.3.md").write_text(
            "# Deckstride 1.2.3\n\nHighlights. [Changelog](../../changelog.md) "
            "[Plan](../plan.md)\n")
        text = notes.release_notes(self.root, "1.2.3", TREE)
        self.assertTrue(text.startswith("Highlights."))
        self.assertIn(f"]({TREE}/docs/changelog.md)", text)
        self.assertIn(f"]({TREE}/docs/development/plan.md)", text)
        self.assertIn("Built by GitHub Actions;", text)

    def test_changelog_collects_versions_since_last_formal_release(self):
        changelog = ("### 1.2.5\n\n- five [x](a.md)\n\n### 1.2.4\n\n### 1.2.3\n\n- three\n\n"
                     "### 1.2.2\n\n- two\n")
        (self.root / "docs/changelog.md").write_text(changelog)
        (self.root / "docs/development/release-notes/v1.2.2.md").write_text("old")
        text = notes.release_notes(self.root, "1.2.5", TREE)
        self.assertTrue(text.startswith("### 1.2.5\n\n- five"))
        self.assertIn(f"]({TREE}/docs/a.md)", text)
        self.assertIn("### 1.2.3\n\n- three", text)
        self.assertNotIn("1.2.4", text)
        self.assertNotIn("two", text)
        self.assertEqual(notes.changelog_since_release(changelog, "1.2.3", lambda v: False),
                         "### 1.2.3\n\n- three\n\n### 1.2.2\n\n- two")
        self.assertIsNone(notes.changelog_since_release(changelog, "1.2.4", lambda v: True))

    def test_last_section_and_missing_version(self):
        self.assertEqual(notes.changelog_section(CHANGELOG, "1.2.2"), "- Older.")
        self.assertIsNone(notes.changelog_section(CHANGELOG, "9.9.9"))
        self.assertIsNone(notes.changelog_section("### 1.0.0\n\n### 0.9.0\n- x\n", "1.0.0"))
        out = self.root / "notes.md"
        with contextlib.redirect_stderr(io.StringIO()) as err:
            code = notes.main(["9.9.9", "--tree-url", TREE, "--output", str(out),
                               "--root", str(self.root)])
        self.assertEqual(code, 2)
        self.assertIn("### 9.9.9", err.getvalue())
        self.assertFalse(out.exists())
        self.assertEqual(notes.main(["1.2.2", "--tree-url", TREE, "--output", str(out),
                                     "--root", str(self.root)]), 0)
        self.assertTrue(out.read_text().startswith("- Older."))


if __name__ == "__main__":
    unittest.main()
