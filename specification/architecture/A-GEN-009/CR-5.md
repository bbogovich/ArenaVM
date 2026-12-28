---
id: A-GEN-009.CR-5
target: A-GEN-009
kind: correction
version: 0.4.9
date: 2026-12-28
issue: "#35"
summary: "as built (#35): the package declares Elite Force II's data file, screen, entity class and animation names"
from: 9ff3d96a26bc
to: 46a58e1b99e0
---

## Clauses

@ P2 edit
~ provides: the boundary check, which fails on any shared file naming a game (`tools/check_boundaries.py`), and the name check, which fails on [-a new-]{+any+} name of one game's data in shared code and
~ compares only where all three games' data is found (`tools/check_names.py`)

## Files

(none)
