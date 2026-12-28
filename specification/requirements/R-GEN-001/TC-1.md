---
id: TC-1
title: A shared file that names a game fails the gate
verifies: [C1, C3]
---

`tools/check_boundaries.py` lists every shared file naming `games::<game>`; run by `scripts/check.sh`. A fixture file that names one is reported.
Until the last case is gone the check holds a list of the remaining files, which may only shrink.
