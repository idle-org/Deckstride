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

- **Raw frame v2** ([contract](../interfaces/extraction-cache.md#raw-frame-v2--01102)):
  slide artifacts end with CRC-32 rather than SHA-256. SHA-256 over an 8 MiB frame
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

## Further avenues (not implemented)

- Source identity hashes the whole PDF with SHA-256 on open (≈260 ms for 61 MB, estimated from the measured hash throughput)
  before the first frame. A faster or metadata-keyed identity would change the
  `slides-v1` namespace contract and should be decided explicitly.
- Folder slides SHA-256 each source image on every request, by contract ("hashed
  before any old artifact is trusted"). A per-worker `(len, mtime)` memo would speed
  warm folder reads but weakens that guarantee.
- The output host drops all textures on each frame change; pre-uploading the
  neighbouring slide could reduce output switch latency. Measure on physical displays.
- `native.rs` (`window_event` ≈420 lines) and `presenter_ui.rs` hold several functions
  over 150 lines; splitting them needs native-window testing beyond headless CI.
