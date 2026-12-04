# Remote control v1

Deckstride can accept slide control from [Bitfocus Companion](../../companion-module/README.md)
or any other show controller over plain HTTP. The listener is **off by default**;
enable it in **Preferences → General → Remote control (Companion)**, which stores
the [`remote_control`](settings.md) settings table.

- Default address `127.0.0.1:18090`. **Accept other computers on the network**
  listens on `0.0.0.0` instead; allow the TCP port through the presenter computer's
  firewall. The PowerPoint video monitor uses 18080, so both can run side by side.
- The feed is **unauthenticated** and intended for a trusted show network.
- Requests carrying an `Origin` header (sent by web browsers) are refused with
  `403 {"error":"browser_origin_refused"}`, so a web page cannot drive the show.
  No CORS headers are sent.
- The listener runs in its own thread. Commands pass through a bounded queue (16)
  to the UI thread, which applies at most 8 per poll and never waits on the network.
  At most 8 connections are served at once; further clients are closed. A request
  head is limited to 8 KiB and each socket read/write to 2 seconds.
- A port that is already in use is retried for about 2 seconds and then reported in
  Preferences; Deckstride keeps presenting.

Every response is JSON with `Connection: close` and `Cache-Control: no-store`.

## `GET /status`

Snapshot published by the UI thread after each poll (about every 8 ms when it
changed). Query strings are ignored. Fields (camelCase):

| Field | Type | Meaning |
| --- | --- | --- |
| `api` | integer | Contract version, `1`. |
| `appVersion` | string | Deckstride version. |
| `ready` | boolean | Settings loaded; commands are accepted. |
| `loading` | boolean | A document is opening. |
| `documentLoaded` | boolean | A PDF or picture folder is open. |
| `documentName` | string | File or folder name only, never the path; empty without document. |
| `currentSlide` | integer | One-based selected slide; `0` without document. |
| `totalSlides` | integer | Slide count; `0` without document. |
| `displayedSlide` | integer or null | One-based slide the audience output confirmed; null while blanked, before the first frame or without outputs. |
| `blanked` | boolean | Slides screens show the blank picture/black. |
| `outputs` | integer | Configured audience (Slides) screens. |
| `displayTrial` | boolean | A display change awaits Keep/Revert. |
| `timerMode` | string | `elapsed` or `countdown`. |
| `timerRunning` | boolean | Timer counting (false when a countdown reached zero). |
| `timerWaiting` | boolean | Timer reset and waiting for the first presentation action. |
| `timerSeconds` | integer | Elapsed seconds, or remaining seconds (rounded up) in countdown mode. |
| `timerLimitSeconds` | integer or null | Countdown length; null in elapsed mode. |
| `autoplay` | boolean | Autoplay enabled. |
| `autoplaySeconds` | number | Autoplay interval in seconds (0.25–3600). |
| `autoplayLoop` | boolean | Autoplay loops to the first slide. |
| `zoomed` | boolean | Page zoom is above 1×. |
| `annotations` | integer | Arrows/highlights on the current slide (0–64). |

Notes, slide content, file paths and monitor names are never included. Clients must
ignore unknown fields; new fields may be added without a version change. A removed
or retyped field raises `api`.

## `POST /control/<command>`

| Path | Effect |
| --- | --- |
| `/control/next`, `/control/previous` | One step, like the arrow keys; stops at the first/last slide. Also works during a display trial. |
| `/control/first`, `/control/last` | First or last slide. |
| `/control/goto/<n>` | One-based slide `n` (1–999999, digits only). |
| `/control/blank`, `/control/blank/toggle` | Toggle blank, like **B**. |
| `/control/blank/on`, `/control/blank/off` | Set blank explicitly; repeating is harmless. |
| `/control/timer/toggle`, `/start`, `/pause`, `/reset` | Presenter timer; start/pause do nothing when already in that state. |
| `/control/autoplay`, `/autoplay/toggle`, `/on`, `/off` | Autoplay, saved like the menu checkbox. |
| `/control/annotations/clear` | Remove the pointer and all marks. |
| `/control/zoom/reset` | Return page zoom to fit. |

Changing slides follows the presenter's rules: it clears annotations and zoom,
starts an auto-start timer and restarts the autoplay interval. Only the blank
commands change output visibility.

Responses: `200 {"ok":true}` when applied, otherwise `{"error":"<code>"}`:

| Status | Code | Meaning |
| --- | --- | --- |
| 409 | `not_ready` | Settings are still loading. |
| 409 | `no_document` | Navigation without an open document. |
| 409 | `display_trial` | first/last/goto wait for Keep/Revert of a display change. |
| 422 | `slide_out_of_range` | `goto` beyond the last slide. |
| 503 | `busy` | Command queue full. |
| 503 | `deckstride_unavailable` | The UI did not answer within 2 seconds. The command may still be applied later. |
| 404 | `unknown_command` / `not_found` | Unrecognized path. |
| 405 | `method_not_allowed` | Wrong method for `/status` or a control path. |
| 403 | `browser_origin_refused` | Request had an `Origin` header. |

Example:

```sh
curl -s http://127.0.0.1:18090/status
curl -s -X POST http://127.0.0.1:18090/control/goto/12
```
