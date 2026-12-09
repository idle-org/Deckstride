import os
from pathlib import Path
import re
import subprocess
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/github-release-version.sh"
VERSION = re.search(r'(?ms)^\[workspace\.package\].*?^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text())[1]


def run(**env):
    clean = {k: v for k, v in os.environ.items() if k not in ("INPUT_TAG", "GITHUB_REF_TYPE", "GITHUB_REF_NAME")}
    return subprocess.run(["bash", str(SCRIPT)], env={**clean, **env}, capture_output=True, text=True)


class ReleaseVersionTests(unittest.TestCase):
    def test_matching_tag_publishes(self):
        result = run(GITHUB_REF_TYPE="tag", GITHUB_REF_NAME=f"v{VERSION}")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, f"version={VERSION}\npublish=true\n")

    def test_branch_or_manual_run_only_builds(self):
        self.assertEqual(run(GITHUB_REF_TYPE="branch", GITHUB_REF_NAME="main").stdout,
                         f"version={VERSION}\npublish=false\n")

    def test_manual_release_tag_never_publishes(self):
        result = run(INPUT_TAG=f"v{VERSION}", GITHUB_REF_TYPE="branch", GITHUB_REF_NAME="main")
        self.assertEqual(result.stdout, f"version={VERSION}\npublish=false\n")

    def test_other_tags_fail(self):
        for tag in (f"v{VERSION}.github.rc", "v0.0.1", VERSION):
            with self.subTest(tag=tag):
                result = run(GITHUB_REF_TYPE="tag", GITHUB_REF_NAME=tag)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("does not match", result.stderr)


class MirrorWorkflowTests(unittest.TestCase):
    def test_mirror_copies_branches_and_tags_to_gitea(self):
        text = (ROOT / ".github/workflows/mirror-gitea.yml").read_text()
        self.assertIn("https://proxy.dandaedre.com/gitea/idle-org/deckstride.git", text)
        self.assertIn("push --force --prune", text)
        self.assertIn("'refs/heads/*:refs/heads/*' 'refs/tags/*:refs/tags/*'", text)
        self.assertIn("secrets.GITEA_MIRROR_TOKEN", text)
        self.assertNotIn("--mirror", text)  # would also push GitHub's refs/pull/*


if __name__ == "__main__":
    unittest.main()
