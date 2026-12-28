---
id: A-GEN-001.CR-1
target: A-GEN-001
kind: revision
version: 0.4.2
date: 2026-12-28
issue: 2
summary: "as built (#2): start-up takes set-up commands from the active game; the data folder and settings writes are shared in src/setup.rs"
from: 8a14fe761269
to: 2ab00fbfc57e
---

## Clauses

@ P1 edit
~ provides: start-up (`src/main.rs`), which sets the working folder and hands the run to Alice's code or to the
~ shared [-loop-]{+loop, after the active game's set-up commands; the configured data folder and private settings files
~ (`src/setup.rs`)+}

## Files

(none)
