# Changelog

## Unreleased

### 0.8.1

- **GitHub is now the primary repository**, at `https://github.com/idle-org/Deckstride`;
  Gitea is a read-only mirror. `.github/workflows/mirror-gitea.yml` force-pushes every
  GitHub branch and tag to Gitea after each push, every 8 hours and on demand, so
  Jenkins CI and badges keep running there. The Gitea push mirror to GitHub was
  removed. README, user guide, Cargo `repository` (the About source link),
  cargo-binstall and the Companion manifest now point to GitHub.
- **Automatic releases.** Pushing a `vX.Y.Z` tag now builds and publishes the full
  GitHub release (the `vX.Y.Z.github.rc` route is gone), then copies it with the same
  message and files to Gitea (`scripts/gitea_release.py`, which waits for the mirrored
  tag). Both need the `GITEA_MIRROR_TOKEN` repository secret. Tested with a fake Gitea
  server and on Stage Info's live Gitea; the workflow runs for the first time on the
  next tag.
- **Website** at `https://idle-org.github.io/Deckstride/` (`site/`, published by
  `.github/workflows/pages.yml`): features with screenshots, install steps per system
  with a download button that picks the visitor's system and the latest release, the
  main shortcuts and a FAQ. Checked in headless Firefox at desktop and phone widths;
  the first deployment needs Pages enabled with source "GitHub Actions".

### 0.8.0

- Remote control for Bitfocus Companion and other show controllers: an opt-in
  HTTP listener (Preferences → General → Remote control, default port 18090,
  loopback only unless other computers are allowed) serves `GET /status` and
  accepts next/previous/first/last/go-to, blank toggle/on/off, timer
  start/pause/reset, autoplay on/off, clear annotations and reset zoom. Commands
  follow the presenter's own rules, browser requests are refused, and the UI thread
  never waits on the network. New settings table `remote_control`; contract in
  [remote control v1](interfaces/remote-control.md).
- New [Companion module](../companion-module/README.md) (`companion-module/`) with
  actions, feedbacks, variables and layered presets for slides, blanking, timer,
  autoplay and tools. Tested with mock data and against a running Deckstride on
  Linux; not yet tested inside a Companion install or on Windows/macOS.

### 0.7.4

- A `vX.Y.Z.github.rc` tag now publishes a complete GitHub release from GitHub
  Actions: Linux, Windows and macOS archives, the universal macOS app DMG,
  `SHA256SUMS`, and a release message built from the release notes or the changelog
  entries since the last formal release. Plain `vX.Y.Z` tags still only build. The
  macOS job also produces the per-architecture archives, and the workflow uses the
  current Node.js 24 versions of the checkout and artifact actions. See
  [GitHub release build](development/releases.md#github-release-build).

### 0.7.3

- GitHub release build: run the macOS job on `macos-latest`; GitHub no longer
  serves the `macos-14` image. The Linux and Windows jobs of the first run (v0.7.2)
  built and packaged successfully.

### 0.7.2

- Proof-of-concept GitHub Actions release build for the mirror: cross-builds the
  Linux and Windows targets and builds a universal macOS `Deckstride.app` in a DMG
  on a native runner, ad-hoc signed, with optional Developer ID signing and
  notarization from repository secrets. Artifacts stay on the run unless a manual
  run attaches the DMG to an existing release. See
  [GitHub release build](development/releases.md#github-release-build).
- Ignore the `-psn_…` argument older macOS versions may pass to apps opened from
  Finder.

### 0.7.1

- README and user-guide download links are now relative, so the same Markdown opens
  the release page of whichever host renders it (Gitea or the GitHub mirror). The
  path climbs past the root on GitHub, where it is clamped, and lands on Gitea's
  `/gitea/` prefix, because Gitea resolves README links one level deeper
  (`src/branch/main/`) than GitHub (`blob/main/`).

### 0.7.0

- All slides, second pass:
  - Opens scrolled to the current slide instead of always at slide 1.
  - The "Change on click" checkbox and the link-coloured "Safe/Live browsing" label
    become a two-way **Click selects** / **Click shows live** switch, with the live
    choice highlighted as a warning.
  - **Show selected** moves to the footer beside **Close**, with the selected and
    current slide numbers; the separate status line above the grid is removed.
  - The slide preview opens centred and has a **Show this slide** button.
- Publish the five-target 0.7.0 release; see the
  [release notes](development/release-notes/v0.7.0.md).

### 0.6.0

- **Left and Right always change slides** on the live presentation, from every window,
  menu and dialog, so nothing on the operator side can interrupt the show:
  - They now also work while the notes editor, notes import, file chooser, quit
    confirmation or startup single-screen question is open, and during a display
    trial (other jumps still wait for Keep or Revert).
  - Focused sliders and other controls no longer also react to them.
  - A focused Slides window forwards previous/next to the Presenter through the new
    optional `request_navigate` acknowledgement field (see the process protocol)
    instead of ignoring them.
  - The only exception is a focused text field before the presentation has started,
    where they move the cursor; once started, they change slides even while typing.
  - Page Up/Down and Space keep their previous rules.

### 0.5.2

- Credit Maximilien Rigaut and the Thirsty Boyz (Codex & Claude) in the About window.

### 0.5.1

- Translate the display-recovery controls shown on Slides windows (the startup
  **Swap Presenter and Slides screens…** item and the **Keep these display
  settings?** prompt). The output process now reads the built-in interface language
  once at startup on a background thread and applies it when each window first
  draws; there is no per-frame or protocol cost. Until it is read, and if settings
  are unreadable, these controls stay in English. Language changes reach them after
  a restart, and language packs are not loaded by the output process.

### 0.5.0

- Add **Menu → Open recent** with the last 10 successfully opened PDFs and picture
  folders (newest first, full path on hover) and **Clear recent**. They are stored
  in the new optional `recent_documents` settings field (see
  [settings](interfaces/settings.md)); existing settings files load unchanged.
- Reorganize the Menu into documents, Autoplay, quick settings,
  Preferences/About and Quit. Preferences and About no longer sit between the quick
  settings, and **Page zoom** follows the zoom checkboxes it belongs to.
- Add **Menu → Edit notes…**; notes editing was only reachable by double-clicking
  the notes pane.
- Fix the Menu being cut off around 400 pixels: **Quit** and, with zoom enabled,
  more items were hidden below a scroll even on tall screens. The menu now uses the
  free screen height and only scrolls when it does not fit.
- Disable **Keep fitted page area when zooming** while page zoom is off, and translate
  the right-click **Revert display change** item.

### 0.4.0

- Add **Menu → About Deckstride…**: the version, source commit, build target and
  profile, running system, license and source repository, with **Copy build info**
  for bug reports. `deckstride --version` (or `-V`) prints the same plain-text
  summary instead of the help text. The build script records the target, profile
  and abbreviated Git commit; builds without Git show the commit as unknown.

### 0.3.0

- Improve the presenter menus after reviewing every window in headless screenshots:
  - Hints, status lines, the menu's "Quick settings" heading and display resolutions
    use a readable 12.5-point small text instead of egui's 9-point default.
  - The Layout window opens on the right, beside the current slide it edits. Its
    checkboxes form an aligned column, sliders show whole numbers with units (`%`,
    `px`) and explain themselves on hover, and the active preset is highlighted.
    Presets now always start from the default layout, so **Notes first** no longer
    keeps unrelated earlier edits.
  - The header groups its buttons (menu, screen setup, presenting aids, timer,
    output visibility) with separators.
  - Header timers stay beside the buttons whenever both fit, measured in the current
    language, instead of moving to a second row on any screen narrower than 1400
    pixels. A 1280-pixel presenter screen gains about 44 pixels for slides and notes,
    and the buttons only reserve a second row when they actually wrap.
  - The slide browser has a window margin, a selector no wider than it needs, and
    clearer slide labels: a bold number with a coloured **CURRENT** or **SELECTED**
    tag, plus a hover outline and pointer. Rows are now placed at a fixed pitch, which
    removes a jump of about 30 pixels whenever a row scrolled out of view.
  - Preferences opens at 540 instead of 760 pixels tall, fitting its longest tab
    without an empty area (the body still scrolls on small screens). Theme, language
    and the slide colours line up in one column, followed by pack import; the Blank
    Slides status sits beside its buttons; the RAM budget slider spans the window;
    and the storage paths are aligned, selectable and fully translated.
  - The Displays window keeps fullscreen choices and **Swap groups** on one row and
    ends with a highlighted **Apply changes** button.

### 0.2.3

- Declare the minimum supported Rust version (`rust-version = "1.93"`, the toolchain
  of the pinned macOS cross-build image) and replace four `Option::map_or_default`
  calls, which a Clippy auto-fix introduced in 0.1.110 but which are unstable before
  that toolchain and broke the macOS release build. Clippy now applies its
  version-aware lints, including `incompatible_msrv`, against 1.93.
- Publish the five-target 0.2.3 release; see the
  [release notes](development/release-notes/v0.2.3.md).

### 0.2.2

- Make the output shutdown test reliable on CI agents such as FreeBSD: its stand-in
  host script is written beside the test binary instead of a possibly `noexec`
  temporary directory, a spawn that hits `ETXTBSY` (a parallel test's fork briefly
  holding the script open) is retried, and any other spawn failure now reports the
  operating-system error instead of only "output did not spawn".
- Fix a FreeBSD-only `ignored_unit_patterns` Clippy error in the sleep-inhibition
  helper, where the guard is `()` without a native backend. The workspace was
  checked with Clippy for `x86_64-unknown-freebsd` to find all such findings at once.

### 0.2.1

- Record operator confirmation of neighbour-texture reuse on two physical screens
  under Linux; Windows and macOS remain unverified.

### 0.2.0

- Change the versioning rule: each feature, user-visible behavior or
  persistent-format subject bumps the minor version (resetting the patch), while
  fixes, documentation and internal cleanup bump the patch, and a patch series never
  exceeds 9. 0.2.0 starts this scheme and covers the performance and cleanup work
  of 0.1.103–0.1.110 below (adaptive preview, parallel preparation, output texture
  reuse, faster folder images, catalogs, refactoring, tests and lints).

### 0.1.110

- Adopt 15 pedantic Clippy lints workspace-wide (enforced by the existing
  `-D warnings` CI), fixing every site: raw-pointer borrows (`&raw mut`), lossless
  `From` conversions, `map_or`, `is_empty` assertions, overflow-free midpoints,
  checked `Instant` subtraction in tests and consistent statement semicolons. The
  declined pedantic lints and their rationale are recorded in
  `docs/development/code-quality-review.md`.

### 0.1.109

- Raise test coverage of the least-covered modules (line coverage 87.70% overall):
  - `output.rs` (69% → 87%): the `--keep-awake` helper reports its lease and exits
    when its pipe closes, and an output host that cannot start is reported.
  - `tools.rs` (71% → 99%): mark dragging, undo/clear, tool restrictions and overlay
    painting of arrows, highlighters and pointer, including zoom-crop culling.
  - `packs.rs` (80% → 90%): theme choices and lookups, same-revision and cross-pack
    locale conflicts, duplicate and broken packs at load, and `pack_root`.

### 0.1.108

- Split the longest functions without behavior changes:
  - `Studio::poll` (497 lines) is now a sequence of named steps, one per worker
    channel, then scheduling, target-edge updates and maintenance. Deck adoption and
    the three longest actions moved into methods.
  - The native `poll` (437 lines) is split into studio and output-host halves.
  - `presenter_view` (1,050 lines) is split into slide panes, previews, notes, header,
    footer, layout editor and Displays window, sharing a per-frame `Chrome` geometry
    struct.
  - The longest function is now the 406-line action dispatch `match`, whose arms are
    all short.

### 0.1.107

- Move the built-in French, Spanish, Japanese, Simplified Chinese, German and
  Brazilian Portuguese translations from Rust match tables into embedded
  `i18n/<locale>.json` catalogs in the language-pack format, checked by the pack
  validation rules (`packs::valid_message`). `localization.rs` shrank from 1,066 to
  324 lines; translations are unchanged (each entry was verified against the old
  tables). The catalogs are parsed once on first use in 0.23 ms.

### 0.1.106

- Scale picture-folder slides and the blank picture with SIMD bilinear resizing
  (`fast_image_resize`, MIT OR Apache-2.0) instead of `image`'s triangle filter. Cold
  1920-pixel slides from a 24-megapixel JPEG took 199 ms instead of 442 ms, and from
  an 8-megapixel JPEG 153 ms instead of 278 ms. Translucent images are resized with
  premultiplied alpha, avoiding dark fringes. Opaque images resize as RGB. Cached
  folder slides stay valid; new renders may differ from old ones by filter rounding.
  A DCT-scaled JPEG decoder was measured and rejected: it saved only ≈40 ms more.

### 0.1.105

- Keep slide textures on the Slides window across slide changes instead of clearing
  every texture: the new slide, its buffered neighbours and the blank picture are
  retained, and after a slide is shown the window uploads one missing buffered
  neighbour per redraw. Next/previous then skip the texture conversion (measured in
  the software renderer at ≈14 ms per change at 1920×1080 and ≈45 ms at 3840×2160).
  Texture memory stays bounded to about three slides per window.

### 0.1.104

- Prepare decks in parallel: background rendering uses half the logical CPUs (1–4
  supervised worker lanes) instead of one worker, never sharing a slide job. On a
  6-CPU machine a 322-slide deck was fully prepared in 2.14 s instead of 3.69 s and a
  43-slide deck in 0.35 s instead of 0.58 s, with unchanged first-slide latency. RAM
  admission reserves a frame per job in flight plus a free foreground slot, so tight
  budgets run fewer lanes rather than blocking; each lane holds its own document copy.

### 0.1.103

- Decide per machine whether a cold first slide is shown as a quick 512-pixel preview.
  A background worker silently renders a built-in synthetic slide once per target
  edge (reusing a saved result for the same machine and edge) and stores
  `preview_calibration` in settings. Previews are used only when the full render is
  estimated at ≥ 60 ms (synthetic scale, ≈80–130 ms for real decks) and at least twice
  the preview cost; fast machines skip the redundant render. Uncalibrated launches
  keep the previous behavior.
- Correct the settings documentation that still described the removed rename import.

### 0.1.102

- Speed up opening and slide preparation with extraction cache v2 (`slides-v2`):
  XXH3-128 source ids instead of SHA-256, CRC-32 frame checksums, no fsync for
  disposable artifacts, a bounded reusable Hayro render cache and single-read folder
  lookups. Measured locally: opening a 61 MB PDF 262 → 15 ms, warm slide hits
  36–46 → 2–3 ms and cold renders 57–70 → 21–22 ms per 1920-pixel slide. Decks
  re-render once; cleanup removes the retired `slides-v1` cache except projects an
  older running version still leases. See the [review](development/code-quality-review.md).
- Remove the legacy `pdf-presenter` settings/cache migration; settings from pre-rename
  builds are no longer imported. The `--display-proof` title and the sleep-inhibitor
  id (`com.beffroi.deckstride`) now use the Deckstride name.
- Windows: the executable's file description and product name are "Deckstride", and
  the PDF association registers `FriendlyAppName` "Deckstride", so "Open with" and
  Default apps show the application name instead of the crate description.
- Windows portable release: `Deckstride-portable-…zip` containing `Deckstride.exe`
  (Linux/macOS and cargo-binstall keep `deckstride`); it no longer ships the Linux
  launcher or PNG icon. Requires `rust_realease` with bundle `executable-names`.
- Code quality: split document loading, share the frame codec with the blank picture,
  rename identity fields (`source_id`, `identity`), and remove redundant frame copies,
  lock-held clones, double pack parsing and per-poll allocations.

### 0.1.101

- Import bounded, data-only language and theme ZIP packs from Preferences. Packs use
  Canvas Pilot-compatible manifests, persist beside settings, load offline at startup
  and appear in the existing selectors without restarting.
- Add editable example packs, ready-to-import ZIPs and pack-format documentation.
- Publish the full five-target release with Linux x86_64, Linux ARM64, Windows x86_64,
  Apple Silicon macOS and Intel macOS portable and cargo-binstall archives; see the
  [release notes](development/release-notes/v0.1.101.md).

### 0.1.100

- Keep the Preferences window size stable while the pointer moves by removing a
  self-referential width constraint and reserving the full footer spacing.

### 0.1.99

- Organize Preferences into General, Performance and Storage tabs. Each tab has its
  own small-screen scroll position, and every Presenter remembers its selected tab.

### 0.1.98

- Shorten the Presenter menu by removing its duplicate All slides command and moving
  theme, language and slide colors into the Preferences window. Keep zoom, fitted
  zoom behavior, automatic Slides output and Autoplay available directly.
- Keep the menu vertically scrollable on small screens while leaving Quit visible
  without scrolling at ordinary Presenter window sizes.

### 0.1.97

- Publish future release assets to both Gitea and GitHub from one reviewed build,
  using a separate named token for each service.

### 0.1.96

- Rename the application, crate, executable, repository links, desktop identity,
  CI publication paths and future packages to Deckstride. Existing releases remain
  unchanged; valid settings migrate to the new location and warm rendered-slide
  caches remain available after the rename.
- Retain the established application icon for the Deckstride release.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests and 13 Python
  helper tests pass. Windows and macOS runtime acceptance remains native testing.

### 0.1.95

- Add an Autoplay menu with persistent Play automatically, per-slide timing and
  loop controls. Timing starts only once the requested slide is visible; transient
  dialogs and safety states pause playback, while manual interaction restarts the
  interval.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python helper tests pass. Full GUI coverage is 83.94% against the 75% floor.

### 0.1.94

- Show the full, selectable path of the running portable executable under
  **Preferences → Storage and preparation**, with guidance for finding its folder
  when updating or removing the application.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python helper tests pass. Full GUI coverage is 83.83% against the 75% floor.

### 0.1.93

- Move the open source name out of the Presenter header and into a dedicated bottom
  footer row with its full canonical path. Long paths truncate to the available
  width and remain available on hover; hiding the footer hides the source details.

### 0.1.92

- Extend the existing Canvas Pilot-inspired appearance menu with Spanish, Japanese,
  Simplified Chinese, German and Brazilian Portuguese alongside English and French;
  System follows supported native locales and safely falls back to English.
- Embed the OFL-licensed Noto Sans CJK collection for standalone Japanese and Chinese
  interface rendering. Catalog lookup is compiled and allocation-free; CJK fonts are
  installed only when selected and never read from disk at runtime.
- Stop rebuilding theme visuals and locale/font state on every frame. Both now update
  only when their selection changes, keeping slide preparation, navigation and output
  rendering paths unchanged.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, optimized build,
  13 Python helper tests and the native-window smoke pass. Full GUI coverage is
  83.89% against the 75% floor.

### 0.1.91

- Promote releases from preview status and add recurring Linux ARM64, Apple Silicon
  macOS and Intel macOS artifacts alongside Linux x86_64 and Windows x86_64.
- Pin the macOS 13 cross-build environment, package portable archives for every
  target, and document the expanded download and cargo-binstall choices.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests and 13 Python
  helper tests pass; full GUI coverage is 84.79% against the 75% floor.

### 0.1.90

- Correct CLI help for confirmed quitting and hold-S screen swapping. Release
  validation outside the sandbox passes full GUI coverage at 84.83% (75% floor).

- Refresh bundled dependency notices and include vendored dependencies when
  collecting licenses; only first-party workspace members are excluded.

- Prepare the Linux/Windows preview release containing the display controls,
  quit confirmation and single-screen view added since 0.1.83. See the
  [release notes](development/release-notes/v0.1.90.md).

### 0.1.89

- Add a Single screen role in Displays: full-window slides with top/bottom edge
  controls, using prepared frames and preserving the ordinary Presenter layout.
  Include a startup-only offer when exactly one screen is initially detected,
  explaining the intended separate Presenter/Slides setup. Disconnects never
  create an offer; confirmed choices persist through the existing display trial.
- Keep audience-host rendering and privacy separate; group swaps leave Single
  screen assignments in place. Cover settings boundaries, startup/hotplug,
  manual selection, output visibility, slide geometry and texture reuse in tests.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python helper tests pass. GUI coverage is blocked by `XOpenDisplayFailed`;
  physical edge-control, placement and latency testing remains pending.
  Windows/macOS builds were not run.

### 0.1.88

- Escape and Ctrl+Q request a shared quit-confirmation dialog, also used by Menu
  Quit and Presenter window close. Cancel/Escape resumes the show; explicit Quit
  closes it only when notes have no pending writes or unsaved edits. Audience
  shortcuts request operator confirmation without showing dialogs or blanking
  Slides. Escape still reverts active display trials first.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python tests pass. GUI coverage remains blocked by `XOpenDisplayFailed` in
  this environment; native physical testing and Windows/macOS validation were
  not performed.

### 0.1.87

- Add per-screen Follow global / Always fullscreen / Always windowed choices in
  Displays. Overrides follow monitor identity through role swaps and hotplug,
  bypass global fullscreen commands, and use the existing Keep/Revert trial.
  Save bounded v1 settings and send resolved per-output modes to the independent
  host, including matching viewport acknowledgments for mixed-mode mirrors.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python tests pass. GUI coverage cannot complete without an accessible display
  (`XOpenDisplayFailed`). Physical mixed-mode display testing remains pending;
  Windows/macOS builds were not run.

### 0.1.86

- Hold S for one second in Presenter or All slides to swap display role groups,
  including during a live show, using the existing timed Keep/Revert trial.
  Ignore repeats and text editing; cancel on release, focus/modifier changes,
  other keys or display topology changes. Preserve shown/blanked output.
- Linux formatting, warnings-denied Clippy/rustdoc, workspace tests, build and
  13 Python tests pass. GUI coverage is unavailable because the native smoke test
  cannot open a display. Physical screen-swap testing remains pending;
  Windows/macOS builds were not run.

### 0.1.85

- Document installation through cargo-binstall using repository release archives,
  an explicit published version and the prebuilt-only strategy. Verify the Linux
  v0.1.83 download and binary resolution with a dry run.

### 0.1.84

- Rewrite the root README for presenters: lead with the tested multi-screen workflow,
  per-screen layouts, fast buffered navigation, monitor reconnection, zoom, live
  tools, safe slide browsing and portable release downloads.
- Add real application screenshots made with the repository's fictional demo PDF,
  covering Presenter, display routing, All slides and the pointer toolbox.

### 0.1.83

- Scale pointers, highlights, arrow shafts and arrow heads against the visible slide
  height so they occupy a comparable share of Presenter previews, 1080p Slides and
  4K Slides, including mixed-DPI screens. Raise the selectable maximum from 32 to 48
  while preserving the lightweight vector overlay path.
- Prepare the 0.1.83 Linux/Windows and one-off Apple Silicon macOS preview release; see the
  [release notes](development/release-notes/v0.1.83.md).
- Pin the memory-budget probe to a Rust 1.93-compatible `sysinfo` release so the
  one-off macOS target builds with the release tool's pinned Apple toolchain.

### 0.1.82

- Disclose the project's MIT license, LLM-generated or LLM-assisted development,
  human review and professional use in the public README.
- Replace the crowded Preferences submenu with a resizable, scrollable Preferences
  window for blank-output artwork, Windows PDF integration, RAM, disk cache, cleanup,
  preparation status and storage paths. Each Presenter owns its own window instance.
- Keep page zoom, fitted-area zoom behavior and automatic Slides output as direct
  quick settings in Menu.
- Linux formatting, Clippy, tests, build, rustdoc and Python helper checks pass.
  Headless line coverage is 68.51%, below the 75% floor; no application behavior
  changed, and physical-display validation was not run.

### 0.1.81

- Retry Presenter activation for a short bounded period during Windows startup,
  after the fullscreen Slides process has had time to map its windows. A Win32
  input-queue fallback improves the chance that arrow keys work immediately, and
  retries avoid disturbing an already-focused Presenter and stop after the startup
  window or when All slides is deliberately focused.
- Host formatting, Clippy, workspace tests and Python helper tests pass, as does
  Windows-target Clippy. Foreground behavior still requires a physical Windows test.

### 0.1.80

- Put a visible **Set as default PDF app…** action directly in Preferences on
  Windows. It registers the portable executable and PDF icon for the current user,
  then opens Default Apps for Windows' required confirmation.
- Formatting, Clippy, workspace tests, Python helper tests and a Windows-target type
  check pass. Selecting the association in Windows remains a physical acceptance check.

### 0.1.79

- Name the two display roles **Presenter** and **Slides** throughout the user-facing
  interface and guide, while preserving existing settings and command-line fields.
- Add an **Edit layout for** selector to every Presenter layout window. Any Presenter
  can edit another connected Presenter screen live, and project/global save or reset
  actions remain scoped to the selected screen.
- Validation: formatting, Clippy, workspace tests, build, rustdoc and Python helper
  tests pass. Headless line coverage is 68.66%; physical multi-screen behavior still
  requires desktop validation.

### 0.1.78

- Reuse one bounded base framebuffer per presentation window for pointer and
  annotation updates instead of scaling and rasterizing the full slide again.
  Slide, zoom, color, DPI, blanking and resize changes invalidate the cache;
  interactive display recovery bypasses it. The cache is capped at 64 MiB per
  output window.
- Build the Windows release executable as a GUI application so it does not open a
  terminal, create presentation windows without activation, and explicitly focus
  the presenter when its initial placement becomes visible.
- Add an optional per-user Windows PDF-app registration from Preferences. It points
  the document icon and open command at the portable executable, refreshes Explorer,
  and opens Default Apps for the user-controlled confirmation.
- Linux all-feature tests, formatting, Clippy, rustdoc, Python tests and the
  optimized build pass; headless whole-application line coverage is 68.39%. Full
  GUI coverage could not run because Xvfb is unavailable, and the local Windows
  cross-check stops at the existing icon build step because MinGW windres is absent.
  Windows multi-monitor latency, initial focus and association behavior remain
  physical acceptance checks.

### 0.1.77

- Add an optional custom picture for Blank presentation in Preferences, shared by
  all audience displays, with a control to restore solid black.
- Save a bounded managed copy independently of the slide cache; load and decode
  in supervised workers. Fit it against black without slide zoom or annotations.
  Failed imports retain the previous choice; unavailable saved pictures fall back
  to black without exposing slides.
- Linux workspace/native tests, 13 Python tests, formatting, Clippy, rustdoc and
  optimized build pass; whole-application line coverage is 84.56%. Windows and
  physical-display acceptance remain pending for this change.


### 0.1.76

- Give every presenter display its own complete visual layout, presets, local
  customization panel/menu and saved project/all-project profiles. Profiles follow
  monitor IDs through reconnects; existing settings remain the fallback.
- Keep slide navigation, output confirmation and timer behavior shared, while
  widget visibility, sizing, placement and bars are independent. Scoped saves
  retain their originating display even when another presenter renders first.
- Add bounded, backward-compatible v1 display layout profiles with examples,
  validation/round-trip tests and multi-presenter save/reconnect regression coverage.
  Linux workspace/native tests, 13 Python tests, formatting and warnings-denied
  Clippy/rustdoc pass; whole-application coverage is 84.78% (75% floor). The Linux
  release binary is rebuilt. Windows/macOS builds and physical display testing
  remain open; no release was published.

### 0.1.75

- Prepare the 0.1.75 preview release with Linux/Windows x86_64 packages and a
  three-display Windows test checklist; see
  [release notes](development/release-notes/v0.1.75.md).

- Explicitly refresh all presenter windows when the shared display-confirmation
  trial changes, independently of status text. Explain that one confirmation on
  any screen applies to all displays. The 0.1.73 repaint fix already removes the
  idle redraw loop that could leave another presenter's dialog stale.
- Add a three-monitor/two-presenter regression that clicks Keep changes in either
  presenter and verifies both dialogs disappear, the entire setup is saved, and
  output remains visible without a second confirmation. Linux workspace/native
  tests, 13 Python tests, formatting and warnings-denied Clippy/rustdoc pass;
  whole-application coverage is 84.56% (75% floor). Linux release binary rebuilt;
  physical three-monitor and Windows/macOS verification remain open.

### 0.1.74

- Reapply all native window placements after monitor topology changes, even when
  assigned monitor IDs and fullscreen flags remain the same. This repairs stale
  positions after the OS relocates windows during unplug/replug cycles.
- Cover repeated third/middle monitor disconnects with presenter and presentation
  mirrors, preserving saved roles and show/blank state; verify topology changes
  invalidate placement for three native windows. Physical reconnect testing remains
  open, including Windows/macOS. Linux workspace/native and 13 Python tests pass,
  along with formatting and warnings-denied Clippy/rustdoc; whole-application
  coverage is 84.56% (75% floor). The Linux release binary is rebuilt.

### 0.1.73

- Stop self-perpetuating native repaint requests that can starve other selected
  displays until their windows receive a click. Honor each window's egui repaint
  deadline with a bounded animation rate, and include new mirrors in state redraws.
  Add a three-window regression exercising rendering without clicks and idle repaint
  limits. Linux workspace/native tests, 13 Python tests, formatting and warnings-
  denied Clippy/rustdoc pass; whole-application coverage is 84.57% (75% floor).
  The Linux release binary is rebuilt. Physical three-monitor and Windows/macOS
  verification remain open.

### 0.1.72

- Preserve the live show when Escape closes All slides, including focused controls
  and keyboard focus moving to the audience window. Escape still reverts display
  trials and closes orphan outputs; B remains the explicit blank shortcut.
- Accelerate held next/previous buttons and navigation keys from single steps to
  bounded batches. Coalesce uncached destinations without render-job queues or
  repeated worker restarts; stop on release/focus loss and retain the last ready frame.
  Linux formatting, warnings-denied Clippy/rustdoc, workspace/native tests and 13
  Python tests pass; whole-application coverage is 84.71% (75% floor). The Linux
  release binary is rebuilt. Windows/macOS and physical-display retesting remain open.

### 0.1.71

- Prepare the 0.1.71 preview release with Linux/Windows x86_64 packages; see
  [release notes](development/release-notes/v0.1.71.md).

- Run automatic disk-cache cleanup once at startup, after initial document/notes
  loading and slide preparation finish, instead of every minute. Preferences edits
  no longer trigger scans; manual expunge remains available. Startup cleanup uses
  disk preparation completion so decks exceeding the RAM budget are supported.
  Linux validation passes, including native GUI tests and 84.46% whole-application
  coverage (75% floor). Windows/macOS checks were not run.

### 0.1.70

- Add configurable disk-cache size and lifetime limits (10 GiB / 30 days by
  default) and manual expunge under Preferences. A supervised background worker
  removes expired/oldest artifacts, protects active decks with process locks,
  reports reclaimed space and errors, and preserves source files and notes.
  Linux formatting, warnings-denied Clippy/rustdoc, workspace/native tests and
  13 Python tests pass; whole-application coverage is 84.39% (75% floor).
  Windows/macOS checks and physical-display acceptance were not run.

### 0.1.69

- Decode the unsupported-platform keep-awake child status with the private
  length-prefixed JSON protocol used by the application. This fixes the FreeBSD CI
  test that incorrectly treated the framed bytes as plain JSON; production sleep
  behavior is unchanged. Linux checks pass with 84.44% whole-application coverage;
  the release binary is rebuilt.

### 0.1.68

- Keep large arrows clean and proportional: shorten the shaft beneath a filled,
  length-bounded triangular head instead of overlapping three thick strokes. Use
  logical tool sizes directly so display DPI does not inflate arrows or highlights.
  Linux checks pass with 84.42% whole-application coverage; the release binary is
  rebuilt.

### 0.1.67

- Add a presenter toolbox with a low-latency pointer, straight arrows and
  translucent highlighter strokes. Send normalized vector overlays through a
  bounded, coalesced output update without rerendering slides or reading files;
  cap each slide view at 64 marks and provide size, color, undo and clear controls.
  Pointer/mark activity can start an armed presentation timer. Linux checks pass
  with 84.30% whole-application coverage; the release binary is rebuilt. Physical
  output latency and appearance remain separate acceptance checks.

### 0.1.66

- Run the optional Linux desktop-launcher installation test only on Linux workers;
  platform-neutral desktop-entry escaping tests still run everywhere. Include the
  installer’s stderr when a real Linux integration failure occurs. Linux checks pass
  with 86.50% whole-application coverage; the release binary is rebuilt.

### 0.1.65

- Hide routine rolling-buffer information when the presenter footer is hidden,
  including its auto-hidden state. Keep active opening and notes-reading feedback
  available without the footer. Linux checks pass with 86.50% whole-application
  coverage; the release binary is rebuilt.

### 0.1.64

- Keep previous/next shortcuts active in the presenter and All slides, even when a
  menu control consumed the key; notes editing and modified shortcuts keep priority.
  Restore an explicit, theme-independent scrollbar at the far right of All slides.
  Label absent browser frames by their actual RAM state: actively loading, cached on
  disk until nearby, waiting, or failed, instead of using the presenter’s generic
  preparation fallback. Linux checks pass with
  86.40% whole-application coverage; the release binary is rebuilt.

### 0.1.63

- Aim double-click fit-width zoom at the clicked page position instead of always
  centering the page. Clamp the crop at page edges as a best effort; a second
  double-click still resets to the whole page. Keep shared presenter/output zoom.
  Linux checks pass with 86.42% whole-application coverage; the release binary
  is rebuilt. Physical pointer/display acceptance remains separate.

### 0.1.62

- Keep the default timer at zero when a deck's initial slide is merely displayed.
  Start it on the first navigation, zoom or output visibility action. Rename Restart
  to Reset: it now returns to zero and rearms this action trigger, while explicit
  Start still begins immediately and Pause cannot be undone by later activity.
  Linux checks pass with 86.54% whole-application coverage; the release binary
  is rebuilt. Physical presentation timing remains a separate acceptance check.

### 0.1.61

- Keep Displays, Layout and fullscreen as header buttons and remove their Menu
  duplicates. Add direct Start/Pause and Restart timer header buttons; remove
  timer controls from Menu while retaining them in Layout's timer settings.
  Wrap controls on narrow windows and reserve a separate row for header clocks.

### 0.1.60

- Match the zoom-enabled current preview to the first connected presentation
  output's aspect ratio. Fit-width, wheel zoom and panning now show the same crop
  in that preview and output, rather than fitting independently to the preview pane.
  Report actual output-window dimensions for windowed/resized output; use monitor
  dimensions until reported. No image copies or PDF rendering are added.
  Linux checks pass with 86.35% coverage, including actual preview-mesh crop
  comparisons and portrait-page fit-width regression checks. Physical display
  acceptance remains separate.

### 0.1.59

- Increase the Menu dropdown height from 520 to 720 logical pixels so Quit stays
  accessible without scrolling on taller screens. Limit it to the space below
  its button and retain scrolling on smaller windows.

### 0.1.58

- Double-click an unzoomed current preview or presentation output to fit the page
  width to that viewport (within the existing 8× limit). Double-click while zoomed
  still resets to the whole page. Reuse the buffered texture and shared zoom state;
  update English/French gesture hints and the guide. Linux checks pass, including
  pointer-gesture regression tests and 86.22% whole-application coverage.

### 0.1.57

- Fix tiny clock/timer text in the header, above slides and below notes: use the
  reserved row height and account for labels/padding. Put large header timers,
  or timers in narrow windows, on a separate row below the menu controls.
  Regression checks verify rendered text size and separation from slides.
  Linux workspace tests, 13 Python tests, formatting and warnings-denied
  Clippy/rustdoc pass; release binary rebuilt. Coverage measurement failed twice
  on corrupt LLVM worker profiles after the tests passed.

### 0.1.56

- Move the presenter header fullscreen button after Menu, Displays, All slides
  and Layout, keeping the hide-header icon at the far left.

### 0.1.55

- Let zoom expand portrait/landscape pages into each screen without stretching,
  instead of trapping them inside the original fitted area. Save an opt-in
  “Keep fitted page area when zooming” preference. Keep buffered texture reuse,
  bounded drawing, pointer anchoring and shared zoom/center across outputs.
  Linux regression checks cover aspect ratio, screen fill, edges, settings and
  pixel output without new texture uploads. Physical multiscreen testing remains open.

### 0.1.54

- Add globally saved, default-off page zoom (1×–8×), wheel/pinch zoom, drag panning
  and double-click reset from the presenter/current preview or any output. Mirror
  the crop with lightweight ordered messages; reset on slide changes and preserve
  visibility. Reuse buffered textures without new rendering, file I/O or image
  allocations. Explain sharpness/CPU tradeoffs and warn on repeated slow frames.
  Bundle a licensed renderer patch for bounded scanline sampling and parallel crop
  bands (four threads maximum). Local software-drawing medians: ~5 ms at 1080p,
  ~16 ms at 4K; physical multicreen/OS acceptance remains separate.
  Linux checks cover input, pixels, opt-in migration and disk-free output buffering.

### 0.1.53

- Import UTF-8 TXT notes separated by hyphen lines or Markdown notes separated by
  level-one headings, via Menu or presenter drag-and-drop. Review before converting
  to a complete presentation notes sidecar; preserve remaining notes/source files,
  detect external conflicts and keep processing off the presentation thread.
  Document examples and mapping in the README. Linux regression coverage includes
  parsers, worker flow, natural ordering, atomic saves and conflict handling.

### 0.1.52

- Load presentation-named notes sidecars before falling back to PDF/folder notes.
  Double-click notes to create a full-deck sidecar if absent and edit the captured
  slide in a resizable editor. Save atomically through an isolated worker, preserve
  source files and other notes, detect external conflicts and retain failed drafts.

### 0.1.51

- Preserve shown/manually blanked output through fullscreen and routing trials,
  confirmation, rollback, hotplug and host recovery. Separate explicit output
  blank requests from diagnostic status, retaining presenter privacy protections.

### 0.1.50

- Compact All slides controls into two short rows on wide windows. Move explanatory
  text to tooltips, remove nested settings cards and reduce padding/button heights;
  keep wrapping and separately scrolling controls for small windows.

### 0.1.49

- Add monotonic elapsed/countdown timing with Start/Pause, Restart, configurable
  duration and first-output autostart. Preserve pauses across slide changes; reset
  on successful source loads and stop countdown at zero. Save timer preferences
  with layouts, and add an 8–120 pixel slide progress bar height control.

### 0.1.48

- Add independent left/right of notes/slides timer positions and raise clock/elapsed
  text size to 320 logical pixels. Reserve side columns, stack shared-side timers,
  fit large timer text to its panel and refit notes in the remaining space.

### 0.1.47

- Escape in the presenter dismisses transient UI without leaving fullscreen or
  blanking output. Add explicit Enter/Exit fullscreen controls in the header and
  menu, using the existing reversible display trial. Apply `--windowed` only at startup.

### 0.1.46

- Choose unsaved RAM budgets from 15% of available memory, with a soft 512 MiB
  floor limited to 20% and a 64 MiB operational minimum for constrained systems.
  Preserve explicit saved budgets and apply the lower limit to both processes.

### 0.1.45

- Distinguish Theme and Language section headings with smaller, bold, muted text
  and separate their selectable submenus with spacing and a divider.

### 0.1.44

- Size Layout scrolling from its resized window rather than the desktop. Remove
  Displays’ forced content width, wrap roles/names, and constrain floating windows
  to the viewport. Bound the browser toolbar separately so short windows retain
  thumbnail space and the Close footer.

### 0.1.43

- Reorganize Layout into padded preset, slide/notes, timer/progress and bar sections.
  Pair timer positions with their controls, explain size units and keep save actions
  outside the settings scroll area. Disable project actions until a document is open.

### 0.1.42

- Remove the redundant All slides heading from the browser content and move Close
  into a fixed bottom-right footer, outside the scrolling thumbnail grid.

### 0.1.41

- Redesign All slides controls with labeled settings cards, a filled Compact/Large
  slider, readable monitor names and a prominent Show selected button. Stack cards
  in narrow windows and explain safe/live browsing alongside its controls.

### 0.1.40

- Draw header/footer visibility icons directly instead of relying on arrow glyphs.
  Use explicit Auto-hide header/footer tooltips and accessible names, switching to
  Keep header/footer visible when the bar is already auto-hidden.

### 0.1.39

- Rename the All slides screen selector to “Show on screen” (French: “Afficher
  sur l’écran”).

### 0.1.38

- Keep the All slides scrollbar at the right edge with a stable gutter. Fit
  thumbnail columns to the available window width, using Preview size as the
  preferred density while retaining slide aspect ratios and virtualized rows.

### 0.1.37

- Double-click a thumbnail in All slides to open a resizable preview without
  changing output. Change on click mode retains live navigation without previews.
  Escape dismisses the preview first; changing documents clears stale previews.

### 0.1.36

- Give All slides a padded toolbar with separate title, preview/display settings,
  and presentation-action rows. Enlarge control spacing and label the browser
  screen selector; rows still wrap in narrower windows.

### 0.1.35

- Hide the previous-slide preview by default; enable it in Layout. Preserve explicit
  visibility choices in saved layouts and verify default/opt-in persistence.

### 0.1.34

- Restrict keepawake to its supported Linux, Windows and macOS targets so the
  FreeBSD CI worker can compile. Other platforms explicitly report sleep protection
  as unavailable while retaining the helper status/parent-pipe lifecycle.
- FreeBSD cross-target Clippy passes for all targets/features; native FreeBSD
  execution awaits Jenkins. Linux checks/native tests and 13 Python tests pass;
  whole-application line coverage is 86.40%.

### 0.1.33

- Prepare local Linux/Windows x86_64 preview artifacts with rust_realease; verify
  all six artifact checksums, portable/binstall archive contents, extracted Linux
  Wayland/X11 smoke, launcher and embedded notices. The installed older tool omits
  portable bundles, so those were assembled from its binaries using the configured
  file list. Windows runtime remains untested; no remote publication performed.

- Associate All slides with a presenter window on Linux: send Wayland's toplevel
  parent hint and X11's transient/dialog hints so tiling desktops can float it.
  Keep the browser separate, resizable and non-modal; refresh its parent after
  presenter recreation. Compositor policies still control placement. Linux tests,
  Clippy/rustdoc, Python checks and X11 native smoke pass; coverage is 86.38%.
  Verified the Wayland parent request before first buffer and actual X11 dialog/
  transient properties. Niri and Windows/macOS runtime testing were not available.

### 0.1.32

- Show a warning beneath the display setup notice whenever either fullscreen
  option is disabled: window positioning can be unreliable, especially on Linux;
  return to fullscreen if affected. Include French text and user-guide guidance.
  Linux checks and native X11 smoke pass; whole-app coverage is 86.70%.
  Windows/macOS runtime checks were not run.

### 0.1.31

- Rename the display setup button to “Apply changes” (French: “Appliquer les
  modifications”). Preserve the 15-second confirmation, automatic revert and
  blanked-output behavior; update the user guide to match. Linux checks and native
  X11 smoke pass; whole-app coverage is 86.78%. Windows/macOS were not tested.

### 0.1.30

- Show “End of slides” in the presenter's Next preview at the last real slide.
  This is a non-interactive placeholder, never a deck page, browser entry or
  audience frame. Navigation still stops at the last real slide. Linux tests,
  native X11 smoke, formatting, Clippy/rustdoc and Python checks pass; whole-app
  coverage is 86.82%. Windows/macOS runtime checks were not run.

### 0.1.29

- Draw numbered screen rectangles in Displays using each monitor's pixel aspect
  ratio, including portrait and ultrawide screens. Keep their slots aligned and
  scale the screen number to fit. Linux tests, native X11 smoke, formatting,
  Clippy/rustdoc and Python checks pass; whole-app coverage is 86.72%.
  Physical multi-monitor and Windows/macOS validation were not run.

### 0.1.28

- Add Shift+Space to move back one slide from the presenter; Space still advances.
  Read current input modifiers so Shift works even before the next repaint.
  Preserve text-input focus, slide boundaries and manual blanking. Linux tests,
  native X11 smoke, formatting, Clippy/rustdoc and Python checks pass; whole-app
  coverage is 86.70%. Windows/macOS runtime checks were not run.

### 0.1.27

- Remove Jenkins's Xvfb prerequisite and native-window test wrapper. Keep native
  smoke available locally and all production code in coverage. Temporarily use a
  60% headless Jenkins floor; local full-GUI runs retain the 75% floor. Coverage
  badges still show the actual measurement and tool/test failures remain failures.
  Headless coverage passes at 65.21%; all 13 Python helper tests pass. Jenkins
  shell blocks pass syntax checks; the remote job has not been rerun.

### 0.1.26

- Display transparent slide areas on white by default. Appearance now offers
  Page background and Fit padding color, shared by previews, browser and audience
  output and saved globally. Existing cached slides update without rerendering;
  emergency/manual blanking remains black. Correct PDF alpha conversion and regenerate
  older PDF artifacts under a new key to avoid dark translucent edges. Linux tests,
  native X11 smoke, formatting, Clippy/rustdoc and Python checks pass; full local
  whole-app coverage is 86.40%. Physical multi-monitor and Windows/macOS checks
  were not run.

### 0.1.25

- Make the README user-facing with release-first installation, portable download
  choices and a short presentation workflow. Document updates and optional Linux
  launcher integration in the user guide; remove the stale quickstart version.

### 0.1.24

- Separate elapsed time and clock into labeled boxes with independent Header,
  Above slides and Below notes presets, saved in project/global layouts.
- Add an opt-in presenter slide-progress bar (requested slide / total), distinct
  from loading progress and visible with hidden bars. Older layouts retain defaults.
- Cover settings compatibility/round trips, timer placement and navigation progress.

### 0.1.23

- Put compact arrow icons at the far left of both header and footer to hide or pin
  each bar, retaining localized tooltips and existing edge/right-click reveal.

### 0.1.22

- Keep settings menus open while selecting themes/languages or adjusting Preferences.
  Use nested menus for appearance choices so selections stay inside the menu tree.
- Cover theme/language selection, preference toggles, storage expansion and command,
  outside-click and Escape dismissal with pointer interaction regression tests.

### 0.1.21

- Preview display routing/fullscreen changes for 15 seconds before saving. Keep
  confirms; Revert, Escape, timeout or hotplug restores the prior setup.
- Provide confirmation on both presenter/output screens and startup right-click
  swap on either role, disabled after explicit slide navigation/show.
- Keep output blank during recovery, reject stale confirmations, and leave
  unconfirmed assignments out of preference saves. Test rollback and pointer controls.

### 0.1.20

- Restrict routine agent validation to Linux. Windows/macOS builds and cross-target
  checks run only on explicit request or during requested release preparation.

### 0.1.19

- Continue preparing oversized decks by evicting distant frames, protecting active
  slides and retaining processed disk artifacts. Reload evicted slides on demand.
- Mirror the rolling working set in the output process; account for its pinned
  last frame, discard obsolete reads and free distant frames before replacement.
- Report prepared versus RAM-resident counts, evictions and ETA; reserve READY
  for fully resident decks. Avoid idle eviction loops and refill when budget grows.
- Regression-test pressure, cached reload, idle stability and budget changes;
  exercise the authorized 322-page Ravenous.pdf with a 256 MiB decoded budget.

### 0.1.18

- Use uv-selected Python 3.11+ throughout Jenkins, including badge initialization,
  cleanup, helper tests and nested coverage execution. Launcher tests reuse that interpreter.
- Explain missing Xvfb with worker provisioning instructions; uv manages Python
  and cannot replace the native X server required by GUI tests. Keep GUI coverage mandatory.

### 0.1.17

- Embed application icons in all native windows and the Windows executable.
  Set Linux X11/Wayland identity and provide optional per-user desktop integration.
- Prepare rust_realease configuration for Linux/Windows executables, binstall
  archives and portable bundles, with checksums and preview release instructions.
  No tag, push or remote release is performed by this preparation.

### 0.1.16

- Ensure presenter shutdown can terminate/reap its output process even when the
  supervisor is blocked writing to a full IPC pipe. Run cleanup on event-loop errors
  and destructor paths as well as normal exit.
- Detect loss of the presenter connection. Preserve the last audience frame, but
  allow the orphaned output to exit through its window Close control or Escape.
- Add blocked-pipe shutdown/drop regression coverage and native Linux/X11 orphan
  Close/Escape tests. Windows/macOS runtime acceptance remains pending.


### 0.1.15

- Give Windows PDF/folder dialogs the active presenter window as their owner, so
  they remain above its fullscreen view. Restore owner input/focus on completion,
  including worker failure/timeout; temporarily lower a topmost slide browser.
- Permit only one outstanding chooser request across all presenter windows. Disable
  Open controls while it is active; repeated clicks cannot queue more dialogs.
- Test a 100-request burst, cancellation, selection, failures, retry and owner IPC.
  Windows compilation passes; native Windows modal placement still needs user retest.


### 0.1.14

- Replace the floating Menu with an anchored dropdown; present display assignments
  as numbered cards with direct role choices.
- Raise/focus the windowed slide browser over fullscreen presenter windows and
  restore an existing browser when opened again; add an explicit Close control.
- Show output by default on document open, with a saved opt-out. Distinguish disabled
  output using a colored indicator and NO OUTPUT DISPLAYED, including with hidden bars.
- Add Canvas Pilot’s 20 built-in palettes and System/English/French interface and
  progress preferences. Persist globally with backward-compatible settings defaults.
  Detailed diagnostics remain verbatim; other languages/external packs are not bundled.
- Retain emergency blanking, topology privacy protection and existing RAM preparation.


### 0.1.13

- Prepare every slide at the largest active screen resolution (4096-pixel edge cap),
  using two supervised workers and a quick cold preview. Reopen verified processed
  frames without rerendering or decoding; avoid redundant preview renders on cache hits.
- Retain the complete prepared deck in presenter and output RAM. READY requires both
  buffers; preparation pauses explicitly at the configurable RAM budget instead of
  evicting slides and incurring later disk reads. Resolution/host changes reset readiness.
- Show preparation stage, slide counts, cache reuse, RAM use and estimated time left;
  retain a compact notification when menus are hidden. Keep errors visible separately.
- Test warm-cache reuse, budget pause/resume, resolution changes and navigation after
  deleting source/cache files, including eight slides in the independent output host.


### 0.1.12

- Implement the approved native presenter workflow: independently sized/hidden widgets,
  fitted notes, project/global layout saves, recoverable header/footer, digit+Enter
  jumps, windowed virtualized slide browser and saved mirrored display groups.
- Load real PDFs and naturally ordered image folders with annotation/sidecar/global
  notes, progressive rendering and SHA-256 verified atomic raw-frame caches.
- Bundle Hayro, image codecs and UI fonts; supervise same-executable worker processes,
  preserve independent presentation output, recover host failures blanked and request
  process-scoped sleep protection including an X11 screensaver/DPMS fallback.
- Add native user and format documentation plus real rendering, UI, persistence,
  malformed-input and stuck-worker recovery tests. Physical multi-OS acceptance and
  further performance/resource hardening are tracked in the native implementation record.


### 0.1.11

- Add independently hideable presenter header/footer to the HTML concept, with
  edge-hover reveal and right-click controls to restore/pin either bar. Hidden bars
  release space; transient reveals overlay the content and remain usable on hover.
- Save pinned bar visibility per project/globally. Older layouts default to both
  visible; temporary reveals never change saved preferences. Native UI remains pending.
  Validation: JavaScript syntax and 67 Firefox checks (19 bar-visibility/recovery,
  24 layout/persistence and 24 slide-browser/display-group regressions).

### 0.1.10

- Add number + Enter slide jumps and a separate windowed thumbnail browser to the
  HTML concept. Preview size is adjustable; clicks select without changing output
  unless Change on click is enabled. Explicit Show selected changes the slide.
- Allow several simulated monitors per presenter/presentation role, with group swap
  and missing-monitor fallback. The slide browser has a simulated monitor preference,
  defaulting to presenter; actual monitor routing and native implementation are pending.
  Validation: JavaScript syntax, real Firefox popup inspection, 24 navigation/popup/
  mirrored-display checks and 24 existing layout/persistence regression checks.

### 0.1.9

- Allow hiding the current-slide preview in the HTML concept and saved layouts.
  Hiding all previews expands visible notes; presentation status remains visible
  in the footer regardless of preview visibility. Existing saved layouts still load.
  Validation: JavaScript syntax and 24 Firefox browser checks, including hidden-current
  persistence, all-preview space recovery and continued navigation/output status.

### 0.1.8

- Add explicit project/all-project layout saves to the HTML concept using browser
  storage. Project overrides take precedence; a reset-to-default action removes only
  the current override. Two demo projects allow reviewing scope and reload behavior.
  Invalid/unavailable storage reports a failure without interrupting layout editing.
  Native settings remain unimplemented. Validation: JavaScript syntax, Firefox
  visual inspection and 17 browser checks for scope, restoration and storage errors.

### 0.1.7

- Extend the HTML presenter concept with a live layout panel: independently hide/show
  and resize previous/next previews, notes, elapsed time and a local HH:MM clock.
  Current-slide size is adjustable; hidden widgets reclaim space. Include balanced,
  slide-focus and notes-first presets, with complete notes automatically fitted.
  Native layout and global persistence remain planned; this is a session-only mockup.
  Validation: JavaScript syntax, Firefox visual inspection and 20 browser checks
  covering widget sizing/visibility, recovered space, presets and long-note fitting.

### 0.1.6

- Add a standalone interactive HTML presenter-menu concept for review: current/next
  slides, auto-fitting notes, display assignment/swap, simulated missing screens and
  settings preview. Use “Presentation” for the viewer-facing output in the concept.
  No native UI or global configuration changes; choices last only for the page session.
  Validation: JavaScript syntax check, Firefox visual inspection and 10 browser
  interaction checks covering navigation, assignments, fallback, menus and note fitting.

### 0.1.5

- Default both presenter and audience windows to fullscreen on every platform;
  `--windowed` keeps both decorated, including single-display rehearsal.
- Record planned picture-folder slides in natural filename order, sidecar/global
  JSON/TOML notes, and complete notes fitted to the available presenter pane.
  Folder loading and notes layout remain unimplemented in this display proof.
- Validation: 16 Rust tests including native smoke, formatting, Clippy/rustdoc,
  10 Python tests, 88.92% whole-application coverage and Linux release build.
  Physical dual-screen startup verification remains pending.

### 0.1.4

- Narrow Linux/X11 fix for mock-window swap/fullscreen transitions: stop resetting
  unaffected windows and stage exit, movement and fullscreen entry without blocking.
  New requests replace pending transitions. Windows and Wayland paths are unchanged.
  Validation: 16 Rust tests including native smoke, Clippy/rustdoc, Windows compile
  check and 89.06% whole-application coverage; Linux physical swap retest is pending.
- User reports Windows swap/fullscreen working smoothly; Linux works but transitions
  were messy. This is partial user evidence, not full platform acceptance.


### 0.1.3

- Added a native dual-screen proof: presenter/current-next controls, fullscreen mock
  audience slides, explicit monitor selection, swapping, blanking and safe windowed
  recovery. One-display rehearsal is clearly identified; no PDF or sleep guard yet.
- Added software rendering and monitor/control tests, real native-window smoke and
  isolated Xvfb CI. Linux/X11 single-display rendering was inspected; physical dual
  display acceptance and Windows/macOS/Wayland runtime testing remain pending.
  Validation: 14 Rust/10 Python tests, lint/docs and 89.13% whole-app coverage;
  Windows, macOS and FreeBSD compile checks passed. CI requires Xvfb.


### 0.1.2

- Added an ordered implementation task list and concrete runtime choices: isolated
  PDF workers/audience host, progressive image caches, bounded recovery, native sleep
  inhibition and measured latency budgets. Dependency/build/package size constraints
  do not take precedence over fast startup and resilience. Require portable executables
  with bundled non-system dependencies and offline clean-machine tests. Choices are researched;
  desktop implementation and physical acceptance remain pending.

### 0.1.1

- Established selectable dual-screen operation on Windows/macOS/Linux as a hard
  acceptance gate and presentation speed as the primary performance goal. Prioritized
  progressive rendering, reusable source-SHA image caches and current/next previews
  with extractable notes. Added physical-display and speed validation requirements;
  cache schema and application behavior remain unimplemented.

### 0.1.0

- Prepared the standalone Deckstride repository with a tested navigation/blanking
  core, an explicit bootstrap executable, agent guidance and implementation plan.
- Added Jenkins validation, whole-workspace coverage and isolated three-badge
  publication, plus generated application/repository artwork. PDF rendering and
  multiscreen GUI are future work; no physical-output acceptance is claimed.
