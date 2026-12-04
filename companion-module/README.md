# Deckstride Companion module

<img src="../crates/deckstride/assets/app-icon.png" width="96" alt="Deckstride icon">

A [Bitfocus Companion](https://bitfocus.io/companion) 5.1 connection module for
Deckstride. It polls Deckstride's opt-in
[remote-control feed](../docs/interfaces/remote-control.md) for slide, output,
timer and autoplay state, and sends slide and show commands.

Deckstride itself is the server: enable **Preferences → General → Remote control
(Companion)** → **Allow remote slide control**. Tick **Accept other computers on
the network** when Companion runs elsewhere, and allow TCP port **18090** (default)
through that computer's firewall. The feed is unauthenticated; keep it on a trusted
show network.

## Actions

| Action                        | Options                          |
| ----------------------------- | -------------------------------- |
| Next slide / Previous slide   | —                                |
| First slide / Last slide      | —                                |
| Go to slide                   | slide number                     |
| Blank audience screens        | Toggle / On / Off                |
| Presenter timer               | Start/pause, Start, Pause, Reset |
| Autoplay                      | Toggle / On / Off                |
| Clear pointer and annotations | —                                |
| Reset page zoom               | —                                |

Refusals (no document, slide out of range, display change awaiting Keep/Revert…)
are written to the connection log.

## Presets

- **Slides**: document name, `Slide 4/12` with a deck-progress bar, current, total
  and next slide.
- **Slide control**: FIRST, PREV, NEXT, LAST (greyed at either end) and GO TO
  (highlighted while on that slide; edit the action for another slide).
- **Blank**: an Output toggle (green LIVE, red BLANK), BLANK and SHOW.
- **Timer**: the timer (press to start/pause; amber under 5 minutes and red at zero
  in countdown mode), its state and RESET.
- **Autoplay and tools**: autoplay toggle, CLEAR MARKS and ZOOM FIT.
- **Timer — large HH / MM / SS**: three digit buttons.

On Companion versions with layered buttons, titled displays draw a small title
above a large value; others get two lines of text.

## Variables

`$(DECKSTRIDE:slide_counter)`, `current_slide`, `total_slides`, `next_slide`,
`next_slide_label`, `displayed_slide`, `slide_progress`, `document_name`,
`document_label`, `output_label`, `blanked`, `outputs`, `timer`, `timer_title`,
`timer_state_label`, `timer_hh`, `timer_mm`, `timer_ss`, `autoplay_label`,
`autoplay_seconds`, `annotations`, `connected` and `app_version` (replace
`DECKSTRIDE` with the connection label).

## Feedbacks

Status unavailable, blanked, live, current slide is…, first slide, last slide, timer
running, timer paused, countdown at or below N seconds, countdown reached zero,
autoplay on, display change waiting, page zoomed, current slide annotated.

## Development

Use Node.js 22.20+ (22.x):

```sh
npm ci
npm test
npm run check
npm run package   # writes deckstride-<version>.tgz for Companion's module import
```

Import the `.tgz` in Companion under **Modules → Import module package**, or point
Companion's developer modules folder at this directory's parent. `node_modules/`,
`pkg/` and packages stay untracked. Tests use the shared
`../docs/interfaces/examples/remote-status-v1.json` fixture.
