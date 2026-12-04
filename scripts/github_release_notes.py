#!/usr/bin/env python3
"""Write the GitHub release message for a Deckstride version.

The body is ``docs/development/release-notes/vVERSION.md`` when it exists. Otherwise
it is the ``### VERSION`` changelog section plus the older sections back to, but not
including, the last version with a release-notes file (the previous formal release).
Relative Markdown links are made absolute against the tagged source tree so they work
on the release page. A short footer names the build commit and the macOS first-launch
steps.
"""

import argparse
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
LINK_RE = re.compile(r"(\]\()([^)\s]+)(\))")


def changelog_section(changelog, version):
    """Return the body of ``### version`` in ``changelog``, or None."""
    lines = changelog.splitlines()
    heading = f"### {version}"
    try:
        start = next(i for i, line in enumerate(lines) if line.strip() == heading) + 1
    except StopIteration:
        return None
    end = next((i for i in range(start, len(lines)) if lines[i].startswith("#")), len(lines))
    body = "\n".join(lines[start:end]).strip()
    return body or None


def changelog_since_release(changelog, version, has_notes):
    """Return ``version``'s changelog section and older ones since the last formal release.

    ``has_notes(v)`` tells whether version ``v`` has a release-notes file. Sections
    are titled when more than one is included. Returns None when ``version`` is absent.
    """
    versions = re.findall(r"^### (\d+\.\d+\.\d+)\s*$", changelog, re.M)
    if version not in versions:
        return None
    included = []
    for candidate in versions[versions.index(version):]:
        if candidate != version and has_notes(candidate):
            break
        body = changelog_section(changelog, candidate)
        if body:
            included.append((candidate, body))
    if not included:
        return None
    if len(included) == 1:
        return included[0][1]
    return "\n\n".join(f"### {v}\n\n{body}" for v, body in included)


def absolutize_links(text, base_url, source_dir):
    """Rewrite relative links in ``text`` (a file in ``source_dir``) under ``base_url``."""
    def rewrite(match):
        target = match.group(2)
        if re.match(r"^[a-z][a-z0-9+.-]*:", target, re.I) or target.startswith(("#", "/")):
            return match.group(0)
        path, _, anchor = target.partition("#")
        parts = []
        for part in (Path(source_dir) / path).as_posix().split("/"):
            if part == "..":
                if parts:
                    parts.pop()
            elif part not in ("", "."):
                parts.append(part)
        url = f"{base_url.rstrip('/')}/{'/'.join(parts)}" + (f"#{anchor}" if anchor else "")
        return f"{match.group(1)}{url}{match.group(3)}"

    return LINK_RE.sub(rewrite, text)


def release_notes(root, version, tree_url, commit=""):
    """Return the complete release message for ``version``.

    Raises ValueError when neither release notes nor a changelog section exist.
    """
    root = Path(root)
    notes_file = root / "docs/development/release-notes" / f"v{version}.md"
    if notes_file.is_file():
        body = notes_file.read_text().strip()
        source_dir = "docs/development/release-notes"
        # The page already shows the release title.
        body = re.sub(r"\A# [^\n]*\n+", "", body)
    else:
        notes_dir = root / "docs/development/release-notes"
        body = changelog_since_release((root / "docs/changelog.md").read_text(), version,
                                       lambda v: (notes_dir / f"v{v}.md").is_file())
        source_dir = "docs"
        if body is None:
            raise ValueError(
                f"no docs/development/release-notes/v{version}.md and no "
                f"'### {version}' section in docs/changelog.md")
    body = absolutize_links(body, tree_url, source_dir)
    footer = [
        "---",
        "",
        "**macOS:** open `Deckstride-macos-universal-v{0}.dmg` and drag Deckstride to "
        "Applications. The app is not notarized: on first launch, if macOS refuses to "
        "open it, choose System Settings → Privacy & Security → Open Anyway.".format(version),
        "",
        "Built by GitHub Actions" + (f" from commit `{commit[:12]}`" if commit else "")
        + "; checksums are in `SHA256SUMS`.",
    ]
    return body + "\n\n" + "\n".join(footer) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("version", help="MAJOR.MINOR.PATCH")
    parser.add_argument("--tree-url", required=True,
                        help="URL of the tagged source tree, e.g. https://github.com/o/r/blob/TAG")
    parser.add_argument("--commit", default="")
    parser.add_argument("--output", required=True)
    parser.add_argument("--root", default=str(ROOT))
    args = parser.parse_args(argv)
    try:
        text = release_notes(args.root, args.version, args.tree_url, args.commit)
    except (OSError, ValueError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    Path(args.output).write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
