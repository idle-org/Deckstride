# Deckstride

Control the Deckstride PDF and picture presenter.

In Deckstride open **Preferences → General → Remote control (Companion)** and tick
**Allow remote slide control**. If Companion runs on another computer, also tick
**Accept other computers on the network** and allow the port (default `18090`)
through that computer's firewall. Configure this connection with that computer's
IP/hostname and port. The feed is unauthenticated; use it only on a trusted network.

**Slides** presets show the document name, a `Slide 4/12` counter with a deck
progress bar, and the next slide. **Slide control** has FIRST, PREV, NEXT, LAST and
GO TO (edit the action to choose the slide). **Blank** has an Output toggle that is
green while the audience sees slides and red while blanked, plus explicit BLANK and
SHOW buttons. **Timer** shows the presenter timer (press to start/pause; in countdown
mode amber under 5 minutes and red at zero) and a RESET button. **Autoplay and
tools** toggles autoplay, clears the pointer and marks, and resets zoom.

Go to slide, first and last wait while a display change on the presenter screen is
waiting for Keep/Revert; previous and next still work. Refused commands are written
to the connection log. Offline means Deckstride is not reachable or remote control
is turned off; it does not mean the show stopped.
