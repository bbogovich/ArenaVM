---
id: A-EF-001
title: Elite Force package
status: active
version: 0.6.0
rev: 0
page: HOME
slot: architecture
order: 105
hash: 72ca83283999
refs: [A-GEN-001, R-EF-001, R-GEN-001]
---

P1: provides: Elite Force's profile: its measurements, all assumed, and rules that declare its keys and nothing else
  (`src/games/ef1/mod.rs`)
P2: provides: its default keys and controller buttons (`src/games/ef1/controls.rs`)
P3: provides: `is_data`, which tells its data from other `IBSP` data by the compiled level scripts it holds
  (`src/games/ef1/mod.rs`)
U1: uses A-GEN-001 — the profile it declares, and the detection that asks it
K1: A rule, name or value only Elite Force has MUST be declared here (R-GEN-001).
K2: Its profile MUST NOT take a rule, name or value from another game's package (R-EF-001).
