---
id: A-EF2-001
title: Elite Force II package
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 100
hash: f11cbda18909
reverse_engineered: true
---

P1: provides: Elite Force II's profile and rules: measurements, door, stand-in, blood, dissolving, fonts and menu
  values (`src/games/ef2/mod.rs`)
P2: provides: its default keys and controller buttons (`src/games/ef2/controls.rs`)
P3: provides: ArenaVM's additions to its menus (`src/games/ef2/menus.rs`)
P4: provides: the Borg's adaptive armour and guards (`src/games/ef2/adapt.rs`)
U1: uses A-GEN-001 — the profile it declares
U2: uses A-GEN-007 — the world its rules act on
K1: A rule, name or value only Elite Force II has MUST be declared here (R-GEN-002).
<!-- file: prose.md -->
Only what Elite Force II's data doesn't say is here. Its drive routes are in `scripts/drives/ef2/` and its notes in
`docs/games/ef2/`.
