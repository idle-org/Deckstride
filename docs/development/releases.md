# Releases

GitHub (`https://github.com/idle-org/Deckstride`) is the primary repository. Pushing
a `vX.Y.Z` tag there builds and publishes the release with GitHub Actions and copies
it to the Gitea mirror; see [GitHub release build](#github-release-build). The local
`rust_realease` route below stays available for local builds and as a manual
fallback.

## Manual releases

The standalone `rust_realease` tool (sibling checkout `../rust_realease`) consumes
root `rust-release.toml` and `Cross.toml`. Jenkins still only validates/publishes
badges. The release configuration selects Linux x86_64 GNU, Linux ARM64 musl,
Windows x86_64 GNU, and both Apple Silicon and Intel macOS 13+ targets. Releases are
ordinary releases below 1.0; do not pass `--prerelease` during publication.

Build local artifacts without a token or contacting Gitea:

```sh
CROSS_CONTAINER_ENGINE=podman ../rust_realease/target/release/rust_realease . \
  --package deckstride --compile-only
```

Use the installed `rust_realease` command instead if preferred. Cross must have
access to its configured images. Outputs live under `dist/` (the tool prints the final release directory), including
raw executables, binstall `.tgz` archives, portable bundles, `SHA256SUMS` and an
artifact manifest. Windows portable bundles use ZIP; other targets use `.tgz`.
Since 0.1.102 the Windows portable bundle (`portable-windows`) is named
`Deckstride-portable-…zip` and contains `Deckstride.exe`, via the bundle option
`executable-names`; this requires a `rust_realease` build that supports it (branch
`bundle-executable-names`). Linux/macOS bundles, raw executables and every
cargo-binstall archive keep the lowercase `deckstride` command.
The binaries themselves need no companion assets. Portable bundles add the license,
quickstart and optional Python Linux launcher.
Wayland shells resolve icons through the matching installed desktop entry;
X11 and Windows also receive the embedded native window icon directly.
The Windows PE icon is embedded at build time using winresource/windres.

Keep a clean committed checkout for reusable builds. Private local test PDFs are
ignored and never included in archives. Dependency notices are embedded (`--licenses`)
and regenerated with `python3 scripts/notices.py` after dependency changes.

Before publication, run all checks in [CI](ci.md), inspect bundle contents and
checksums, and test extracted binaries on available native platforms. Cross-built
macOS artifacts require the generated release-page workaround and native Mac testing
when available. Physical multiscreen, sleep and performance acceptance remains in
[the plan](plan.md).

Manual publication (fallback only; the GitHub workflow normally publishes) is a
separate explicit action: create the version tag at the reviewed commit, push that
commit/tag, then run:

```sh
rust_realease . --package deckstride \
  --message-file docs/development/release-notes/vVERSION.md \
  --token-file ../release-tokens.json
```

`release-tokens.json` is an untracked JSON object with `gitea` and `github`
keys. The matching tokens need repository read and release write access. As an
alternative, set `GITEA_TOKEN` and `GITHUB_TOKEN` in the release environment.
The publisher uploads and verifies the same artifacts on both services.

`--dry-run` previews without remote mutation. Before tagging, its missing-tag
prerequisite is expected. Do not use automatic tag/push options as part of local
preparation. Never put credentials in configuration, artifacts or Git.

## GitHub release build

`.github/workflows/release-build.yml` decides from what started it:

| Trigger | Result |
| --- | --- |
| Tag `vX.Y.Z` pushed to GitHub | Build, publish the GitHub release `Deckstride X.Y.Z` (marked latest), then copy it to Gitea. |
| Manual run | Build only; files stay on the workflow run. |
| Manual run, `release_tag` set | Build that tag and attach only the DMG to its existing GitHub release. |

The tag must be exactly `v` + the workspace version, or the run fails before
building (`scripts/github-release-version.sh`). The `vX.Y.Z.github.rc` form used
up to 0.8.0 is no longer accepted; its one release, `v0.7.4.github.rc`, stays on
GitHub. Prepare the version as usual (changelog, version bump, commit), then:

```sh
git tag -a vX.Y.Z -m "Deckstride X.Y.Z" && git push origin main vX.Y.Z
```

The last job, `gitea`, runs `scripts/gitea_release.py`: it waits up to 10 minutes
for the mirrored tag (so Gitea never creates the tag on another commit), then
creates or updates the Gitea release with the same title, message and files. It
uses the repository secret `GITEA_MIRROR_TOKEN`.

The release message comes from `scripts/github_release_notes.py`:
`docs/development/release-notes/vX.Y.Z.md` when present, otherwise the changelog
sections from X.Y.Z back to the previous version that has a release-notes file. Links
are made absolute to the tagged tree, and a footer gives the build commit and macOS
first-launch steps. A re-run of the same tag refreshes the message and replaces the
assets.

Assets, with the same names and layouts as rust_realease, plus the DMG:

- Linux x86_64 GNU, Linux ARM64 musl and Windows x86_64 GNU, cross-built with the
  `Cross.toml` images: binstall `.tgz` and portable bundle each.
- macOS, built natively on `macos-latest` (Apple Silicon) for both architectures:
  binstall and portable `.tgz` per architecture, and one universal
  `Deckstride.app` (`scripts/macos_app.py`: Info.plist, `.icns` from
  `assets/app-icon.png`, macOS 13+) in `Deckstride-macos-universal-vX.Y.Z.dmg`. The
  runner verifies the signature, runs `--version` on both architectures and an
  informational `--smoke-test`.
- `SHA256SUMS` over all of the above.

Without Apple credentials the app is ad-hoc signed: macOS still blocks the first
launch, but the user can allow it from System Settings → Privacy & Security →
Open Anyway, without Terminal. Developer ID signing and notarization run
automatically when these repository secrets exist: `MACOS_CERTIFICATE_P12`
(base64 `.p12`), `MACOS_CERTIFICATE_PASSWORD`, `MACOS_SIGNING_IDENTITY`, and for
notarization `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD` (app-specific
password). That path needs a paid Apple Developer account and has not been
exercised. The app does not yet declare PDF document types, so opening a PDF from
Finder with Deckstride is not supported; use the in-app open dialog or drag and drop.

If Gitea Actions is ever enabled on the mirror, it would also read
`.github/workflows/` (there is no `.gitea/workflows/`), and its runners do not
provide macOS; keep Actions disabled there or add a `.gitea/workflows/` directory.

## Gitea mirror

`idle-org/deckstride` on Gitea is a read-only copy: never push to it. After every
GitHub push (branch, tag or deletion), every 8 hours, and on a manual run,
`.github/workflows/mirror-gitea.yml` clones the GitHub branches and tags and
force-pushes them to Gitea, pruning refs that exist only there. Gitea's Jenkins
webhook then runs CI and the badges as before. The former Gitea push mirror to
GitHub was removed, since it would push the other way. Issues opened on Gitea
before the move stay there.

The mirror and the release copy need the GitHub repository secret
`GITEA_MIRROR_TOKEN`: a Gitea token with write access to the repository (scope
`write:repository`). In a local clone, disable pushes to Gitea with
`git remote set-url --push gitea DISABLED`.

## Website

`site/` (plain HTML, CSS and a small script, no build step) is published at
`https://idle-org.github.io/Deckstride/` by `.github/workflows/pages.yml` on every
push to `main` that touches it, the screenshots in `docs/images` or the app icon.
Repository setting **Pages → Source** must be **GitHub Actions**. The download
button asks the GitHub API for the latest release and links the visitor's
portable archive directly; without it, links open the latest release page.
`tests/test_site.py` checks local links, anchors and the archive name patterns.

## Local validation for 0.1.33

Built Linux x86_64 GNU and Windows x86_64 GNU from commit `6bba0c4` with
`CROSS_CONTAINER_ENGINE=podman rust_realease . --package deckstride --compile-only`.
Artifacts are in `dist/release-oTFW9Q/`. The installed tool is 0.1.6-rc.2: it builds
raw binaries and binstall archives but does not implement the configured portable
bundles. Those two bundles were assembled from the same binaries using exactly the
file list, names and archive roots in `rust-release.toml`; SHA256SUMS covers all six
artifacts. This older tool does not emit an artifact manifest.

All six checksums and all archive member lists were verified. The extracted Linux
portable executable passed native smoke on Wayland and X11, embedded notices were
checked, and the optional launcher was installed in temporary XDG directories and
passed desktop-file-validate. Temporary extracted files were removed. Windows PE
imports list only system DLLs; Linux ELF imports libc/libm/libgcc_s/the loader.
Source validation for the included changes is recorded under 0.1.33 in the
[changelog](../changelog.md); full local Linux coverage was 86.38%.

The dependency-notice regeneration produced no changes. Private untracked PDFs
were preserved and excluded from all archives. No tag, push or remote release was
created. Windows runtime, Niri placement, clean-machine and physical multi-monitor
acceptance remain pending. See [0.1.33 release notes](release-notes/v0.1.33.md).

## Local validation for 0.1.17

Formatting, warnings-denied Clippy/rustdoc, 47 Rust tests (including native X11
icon-property checks), 12 Python tests, desktop-entry syntax validation and
macOS aarch64 compile-check pass. Whole-application line coverage is 84.05%.
The native test now tolerates BadWindow when unrelated desktop windows disappear
during enumeration; other X11 errors still fail. No production code is excluded.
Windows Explorer/taskbar appearance and Linux Wayland shell integration still
need native user confirmation.

`rust_realease --compile-only` successfully built and packaged both targets from
commit `5d12b85`. All seven checksummed files (six packages/binaries plus the
artifact manifest) verify. Inspection confirms seven Windows ICON resources plus
the GROUP_ICON and version resources, and only system DLL imports. Linux ELF imports
are libc/libm/libgcc_s/the loader. The extracted Linux portable bundle passed its
native presenter/browser smoke test and optional launcher installation in temporary
XDG directories; the resulting desktop entry passed desktop-file-validate.
No tag, push or Gitea release was created. Windows native appearance still needs user
testing; import inspection alone does not establish clean-machine acceptance.
