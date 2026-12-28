---
id: M-ALICE-001
title: Alice's saves and preferences
status: active
version: 0.3.2
rev: 0
page: HOME
slot: model
order: 40
hash: 18cb427d844e
reverse_engineered: true
---

F1: slot: quick, auto, one, two or three · key — `<save folder>/<slot>.json`, with `<slot>.previous.json` behind it
F2: format: integer — 12 is written; 1 to 12 are read
F3: game data fingerprint: text — the data the save was made with
F4: campaign: player statistics and the levels visited
F5: preferences: resolution, display, mouse, camera, run, subtitles, bindings and controller settings, in
  `preferences.json`
I1: A save file MUST NOT exceed 8 MiB, an array 10,000 elements or the cached visits 72.
