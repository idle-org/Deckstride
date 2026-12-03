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

## Further avenues (not implemented)

- Folder slides still hash each source image on every request, by contract
  ("hashed before any old artifact is trusted"); this is now XXH3-128 and cheap, so a
  `(len, mtime)` memo is no longer worth weakening the guarantee.
- The output host drops all textures on each frame change; pre-uploading the
  neighbouring slide could reduce output switch latency. Measure on physical displays.
- `native.rs` (`window_event` ≈420 lines) and `presenter_ui.rs` hold several functions
  over 150 lines; splitting them needs native-window testing beyond headless CI.
