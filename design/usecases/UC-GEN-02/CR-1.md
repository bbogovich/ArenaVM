---
id: UC-GEN-02.CR-1
target: UC-GEN-02
kind: revision
version: pending
date: 2026-12-29
issue: "#58"
summary: "as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there"
pins: [definition@0.6.1]
from: 4d080af23b81
to: a2176cdb205e
---

## Clauses

@ meta.screens
- [SCR-GEN-01, SCR-GEN-02]
+ [SCR-GEN-01, SCR-EF-02, SCR-GEN-02]
@ S3 edit
~ [-The-]{+In the first Elite Force the player picks the skill (SCR-EF-02); the+} map is loaded and shown from its player start (SCR-GEN-02).

## Files

(none)
