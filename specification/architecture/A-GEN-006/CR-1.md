---
id: A-GEN-006.CR-1
target: A-GEN-006
kind: revision
version: 0.4.6
date: 2026-12-28
issue: "#18"
summary: "as built (#18): the game loop's steps are in src/arena/viewer/"
from: 73b192ac86b1
to: 7d10ea65d343
---

## Clauses

@ P1 edit
~ provides: the path for every game that isn't Alice: its commands and headless checks (`src/arena/mod.rs`) and the
~ game loop `viewer::run` [-(`src/arena/viewer.rs`)-]{+(`src/arena/viewer.rs`, with the steps of a frame in `src/arena/viewer/`)+}

## Files

(none)
