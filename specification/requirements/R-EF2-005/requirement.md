---
id: R-EF2-005
title: A death thread named too late still runs, once
status: active
version: 0.8.0
rev: 0
page: HOME
slot: requirements
order: 96
source: [F-EF2-1]
requires: [R-GEN-003]
reverse_engineered: true
hash: 9c59ee7868a1
---

C1: The engine MUST run the `killthread` a script names for a character who has already died with none named, once, as
  that character's.
C2: A character whose death thread has run MUST NOT run another, however often one is named for them afterwards.
C3: Naming a `killthread` for a living character, or naming none, MUST NOT run any thread.
C4: A saved game MUST keep that a dead character is still owed a thread.
V1: A script that counts deaths counts one too few, or counts one death twice.
