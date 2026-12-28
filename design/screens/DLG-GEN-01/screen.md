---
id: DLG-GEN-01
title: Game folder chooser
status: active
version: pending
rev: 1
maturity: draft
area: GEN
mockup: none — macOS's own folder chooser; the app draws none of it
serves: [F-GEN-3]
reverse_engineered: true
hash: 3c9f5905d7f0
pins: [definition@0.6.1]
refs: [SCR-GEN-04]
---

E1: prompt | fixed | "Choose the folder you copied your game into, or a .7z or .zip archive of it.", in macOS's file chooser
S1: shown: over setup (SCR-GEN-04)
S2: cancelled: setup stays as it was
I1: entry: setup's folder button (SCR-GEN-04 E6)
I2: choosing a folder → setup says what it holds (SCR-GEN-04 S2 or S3); choosing an archive → Alice's set-up imports it first
