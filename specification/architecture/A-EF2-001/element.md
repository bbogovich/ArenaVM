---
id: A-EF2-001
title: Elite Force II package
status: active
version: 0.4.9
rev: 1
page: HOME
slot: architecture
order: 100
hash: a3507d64fc7c
reverse_engineered: true
refs: [A-GEN-001, A-GEN-007, R-GEN-002]
---

P1: provides: Elite Force II's profile and rules: measurements, door, stand-in, blood, dissolving, fonts and menu
  values (`src/games/ef2/mod.rs`)
P2: provides: its default keys and controller buttons (`src/games/ef2/controls.rs`)
P3: provides: ArenaVM's additions to its menus (`src/games/ef2/menus.rs`)
P4: provides: the Borg's adaptive armour and guards (`src/games/ef2/adapt.rs`)
P5: provides: the names of its data files, screens, entity classes, animations and night-vision mode, which shared
  code reads from the rules (`src/games/ef2/names.rs`)
U1: uses A-GEN-001 — the profile it declares
U2: uses A-GEN-007 — the world its rules act on
K1: A rule, name or value only Elite Force II has MUST be declared here (R-GEN-002).
