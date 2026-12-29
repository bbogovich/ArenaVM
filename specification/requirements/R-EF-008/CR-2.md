---
id: R-EF-008.CR-2
target: R-EF-008
kind: correction
version: 0.11.12
date: 2026-12-29
issue: "#81"
summary: "as built (#81): fights follow the skill the player chose (C7, V2); the infinity modulator is excepted from the Borg's adapting (C6)"
from: 648b13cb9593
to: 3b4f87298ee5
---

## Clauses

@ C6 edit
~ Borg MUST adapt to a weapon after ten hits by it on any of [-them;-]{+them,+} [-that-]{+except+} [-no-]{+to+} [-weapon-]{+the+} [-is-]{+infinity+} [-excepted is assumed.-]{+modulator.+}
@ C7 insert after C6
+ What a character's weapon or blow does, how soon it shoots again, how fast it runs and how easily pain stops it MUST
+ follow the skill the player chose, by the figures of the game's program.
@ V2 insert after V1
+ A fight is as hard at the lowest skill as at the highest.

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,7 @@
+---
+id: TC-3
+title: Fights by skill
+verifies: [C7]
+---
+
+Unit tests of the figures at the lowest, the middle and the highest skill: harm, speed and pause of each weapon and blow, how often pain stops one, how often one turns on the player, how much faster it runs, and the harm of the Forge's turrets.
```
