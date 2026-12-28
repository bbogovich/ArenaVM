---
id: R-GEN-006
title: Maps and models are exported
status: active
version: 0.3.2
rev: 0
page: HOME
slot: requirements
order: 37
hash: 9e3dd4719b9a
source: [F-GEN-4]
requires: [R-GEN-005]
constrained_by: [A-GEN-008]
design: [SCR-GEN-02.E3]
reverse_engineered: true
---

C1: When run with `--extract map` or `--extract model`, a name or `all`, and `--out <folder>`, the engine MUST write
  binary glTF files of the maps, or of the models with their animations, in the folder.
C2: When run with `--extract files`, the engine MUST write images as PNG and copy sounds and music.
C3: Every export folder MUST hold `NOTICE.txt` and a `manifest.json` naming each file, its source and the source's
  SHA-256.
C4: The engine MUST export at 0.0254 metres a unit unless `--scale` says otherwise, with Z up turned to glTF's Y up.
C5: An export of `all` MUST report each item that fails and carry on; an export of one named item that fails MUST end in
  error.
C6: When F6 is pressed in the shared loop, the engine MUST export the current map and show where it went or why not.
V1: An exported file doesn't open, is laid on its side, or has no notice or source recorded.
