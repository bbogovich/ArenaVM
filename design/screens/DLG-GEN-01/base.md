---
id: DLG-GEN-01
title: Game folder chooser
status: active
version: 0.0.1
rev: 0
maturity: draft
area: GEN
mockup: none — macOS's own folder chooser; the app draws none of it
serves: [F-GEN-3]
reverse_engineered: true
hash: e0eee88cbb70
pins: [definition@0.3.1]
---

E1: prompt | fixed | "Choose the folder you copied your game discs into", in macOS's folder chooser
S1: shown: a packaged app holds no game and remembers no folder that exists, and was opened with no arguments
S2: cancelled: the app ends, saying "No game folder was chosen." on the error output
I1: entry: opening the app, before its window
I2: choosing a folder → remembered, and the game starts
<!-- file: prose.md -->
The one question a first run can ask.
