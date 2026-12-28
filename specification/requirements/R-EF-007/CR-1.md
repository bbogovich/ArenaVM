---
id: R-EF-007.CR-1
target: R-EF-007
kind: correction
version: pending
date: 2026-12-28
issue: "#43"
summary: "as built (#43): consoles give a little at a time, saves keep what was taken, an empty weapon gives way"
from: 761d4575b2cb
to: 1771f59f4caa
---

## Clauses

@ C5 replace
- The consoles that give health and energy MUST work with Use.
+ The consoles that give health and energy MUST work with Use, a little at a time until used up, stopped or left; those that give crystals MUST do so by touch.
@ C7 insert after C6
+ What has been taken and what a console has left MUST be kept in a saved game.
@ C8 insert after C7
+ A weapon with nothing to fire MUST say so with its sound and give way to one that can.

## Files

(none)
