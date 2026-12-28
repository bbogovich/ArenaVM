---
id: M-GEN-003
title: Remembered data folder
status: active
version: 0.3.2
rev: 0
page: HOME
slot: model
order: 30
hash: 6a52a206cefc
reverse_engineered: true
---

F1: data folder: path · key — one line of `private/data-path.txt` in the working folder
I1: A packaged app's working folder MUST be `ARENAVM_HOME` if set, else
  `~/Library/Application Support/ArenaVM/<game>`.
I2: An app with a game inside MUST record the data inside it at each launch.
I3: `--data` MUST take precedence over the remembered folder.
