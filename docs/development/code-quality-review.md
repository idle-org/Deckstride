# Code quality and performance review — 0.1.102

Branch `quality/code-health`. Measurements: Linux, Intel i5-8500 (no SHA
instructions), NVMe, release build, 30 pages rendered at a 1920-pixel edge through
`Document::render` (the worker path). They are local snapshots, not acceptance on
other hardware, Windows or macOS.

| Deck | main cold / warm per page | 0.1.102 cold / warm per page |
| --- | --- | --- |
| `big_prez.pdf` (3.6 MB) | 57.5 ms / 36.6 ms | 22.1 ms / 2.2 ms |
| `Ravenous.pdf` (61 MB) | 70.2 ms / 46.1 ms | 21.2 ms / 2.9 ms |

## Changes

- **CRC-32 frame checksum** ([contract](../interfaces/extraction-cache.md)): slide
  artifacts end with CRC-32 rather than SHA-256. SHA-256 over an 8 MiB frame
  cost ≈34 ms here; CRC-32 costs ≈0.5 ms. The checksum guards disposable files against
  truncation/damage only, so cryptographic strength added nothing.
- **No fsync for disposable artifacts**: ≈4.2 ms → ≈1.4 ms per 1920-pixel frame write
  on NVMe (more on slower disks). Settings, notes and the blank picture still sync.
- **Reused Hayro render cache** per worker document (fonts, glyphs, color spaces),
  reset every 32 renders to bound memory: 6–15% faster PDF rasterization alone.
- **One read/hash per request**: `Document::cached_or_render` replaces the worker's
  `cached` + `render` pair, which read and SHA-256-hashed folder images twice per miss.
- **Fewer full-frame copies**: frames are written from parts without a joined buffer,
  and decoded in place instead of `to_vec()`.
- **Background scheduling** searches lazily instead of allocating a deck-sized job
  vector on every poll once preparation is complete.
- **Structure**: `Document::open_inner` (150 lines) split into folder/PDF/notes
  helpers; folder sorting computes each file name once; duplicated frame encode/decode
  in `blank.rs` now shares the document codec; pack installation no longer clones the
  installed pack lists under a lock or parses each archive twice; notes overlay checks
  the merged size without copying all notes twice; assorted redundant clones and
  duplicated match arms removed.

## Follow-up in 0.1.102: cache namespace v2

The legacy `pdf-presenter` settings/cache migration is removed. Source identity moved
from SHA-256 to XXH3-128 under a new `slides-v2` namespace; the retired `slides-v1`
cache is removed during cleanup except for projects an older running version still
leases. Opening (reading and identifying) the source, measured on the same machine:

| Deck | main open / open + first 1920-pixel slide | 0.1.102 |
| --- | --- | --- |
| `Ravenous.pdf` (61 MB) | 262 ms / 309 ms | 15 ms / 18 ms |
| `sample-100mb.pdf` (105 MB) | 462 ms / 509 ms | 36 ms / 39 ms |

## Follow-up in 0.1.103–0.1.110

Measured on the same i5-8500 (6 CPUs); see the changelog for each subject.

- **Adaptive cold preview** (0.1.103): a once-per-screen-size calibration decides
  whether cold slides get a 512-pixel preview first (kept for slow CPUs and very
  large screens, skipped where the full render is already fast).
- **Parallel preparation** (0.1.104): 1–4 background lanes; a 322-slide deck was
  prepared in 2.14 s instead of 3.69 s.
- **Output textures** (0.1.105): the Slides window keeps and preloads neighbouring
  slide textures instead of clearing them on every change (≈14 ms at 1080p, ≈45 ms
  at 4K saved per change in the software renderer). The operator confirmed correct
  two-screen behavior on Linux with a physical second monitor (2026-12-03); other
  platforms remain unverified.
- **Folder images** (0.1.106): SIMD bilinear resizing; a 24-megapixel JPEG slide
  renders cold in 199 ms instead of 442 ms. DCT-scaled JPEG decoding was measured and
  rejected for its ≈40 ms extra gain.
- **Translations** (0.1.107): built-in tables are embedded language-pack catalogs.
- **Structure** (0.1.108): `Studio::poll`, the native `poll` and `presenter_view`
  (1,050 lines) are split into named steps and sections.
- **Tests** (0.1.109): coverage of `output.rs`, `tools.rs` and `packs.rs` raised to
  87%, 99% and 90%; overall line coverage is 87.70%.

### Pedantic Clippy policy (0.1.110)

Adopted and enforced through `[workspace.lints.clippy]`: `assert_is_empty`,
`borrow_as_ptr`, `cast_lossless`, `collapsible_else_if`, `ignored_unit_patterns`,
`manual_midpoint`, `manual_string_new`, `map_unwrap_or`, `range_plus_one`,
`redundant_closure_for_method_calls`, `semicolon_if_nothing_returned`,
`single_match_else`, `unchecked_time_subtraction`, `uninlined_format_args` and
`unnecessary_semicolon`. All existing sites were fixed.

Reviewed and declined:

- `cast_possible_truncation`, `cast_precision_loss`, `cast_sign_loss`,
  `cast_possible_wrap` (≈125 sites): pixel, geometry and UI arithmetic on bounded
  values (frames are at most 4096 pixels per edge); per-site annotations would add
  noise without catching bugs.
- `float_cmp`: exact comparisons are deliberate change detection, not arithmetic.
- `cast_ptr_alignment`: Xlib's format-32 property data is a `malloc`ed `c_ulong`
  array (commented at both test sites).
- `case_sensitive_file_extension_comparisons`: pack entry names are exact by
  contract.
- `needless_pass_by_value`, `option_option`, `unnecessary_wraps`: intentional (an
  owned lease kept alive, "not applied yet" vs "applied: none", a Windows-only error
  path).
- `unreadable_literal` (hex colours), `must_use_candidate`,
  `return_self_not_must_use`, `missing_errors_doc`, `missing_panics_doc`,
  `default_trait_access`, `items_after_statements`, `struct_excessive_bools`,
  `too_many_lines`: style preferences that this application crate does not adopt.
  The longest remaining function is the action dispatch `match` (≈405 lines, short
  arms).

## Further avenues (not implemented)

- Folder slides still hash each source image on every request, by contract
  ("hashed before any old artifact is trusted"); this is now XXH3-128 and cheap, so a
  `(len, mtime)` memo is no longer worth weakening the guarantee.
