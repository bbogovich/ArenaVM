---
id: FL-EF2-02.CR-1
target: FL-EF2-02
kind: correction
version: 0.1.2
date: 2026-12-28
issue: "#19"
summary: "as built (#19): a save is picked from the main menu too, and one that can't be read is said"
pins: [definition@0.4.0]
from: d7705ffa122b
to: e07ad68860ed
---

## Clauses

@ N2 edit
~ decision "allowed [-now?"-]{+now, and readable?"+} → N4 "yes" | N5 "no"
@ N6 insert after N5
+ start "main menu" → N3

## Files

(none)
