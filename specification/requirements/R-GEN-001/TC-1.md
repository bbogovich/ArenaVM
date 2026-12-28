---
id: TC-1
title: A shared file that names a game fails the gate
verifies: [C1, C3, C4]
---

`tools/test_check_boundaries.py`, run by the `boundaries` part of `scripts/check.sh` before
`tools/check_boundaries.py` itself. A fixture file that names a game is reported with its line; each form
of naming is counted and comments and text are not; `src/main.rs` may call `run` and nothing else; a
count above or below the list fails; and the committed list is what the source holds.
