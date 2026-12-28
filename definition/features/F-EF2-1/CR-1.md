---
id: F-EF2-1.CR-1
target: F-EF2-1
kind: clarification
version: 0.3.1
date: 2026-12-28
issue: "#15"
summary: "Definition audit (#15): criteria and wording brought in line with what is built"
from: a55001512648
to: b768d0fc99b8
---

## Clauses

@ meta.requires
- [F-GEN-1]
+ [F-GEN-1, F-EF2-2]
@ AC1 edit
~ Every campaign level has a recorded route to its exit that a player who can die [-survives-]{+finishes+} in [-most-]{+at+} [-plays.-]{+least four of six
~ plays, or what stops it is written down.+}
@ AC2 replace
- Secret levels and the visits' other choices have been played.
+ Each secret level, the fourth training level, the parts of visit 6 other than Telsia's and visit 7 with wrong
+ answers have a recorded route that has finished once.
@ AC3 insert after AC2
+ Each command or setting the level scripts use either does what the original does or is named among the game's
+ known gaps.
@ N1 insert after AC3
+ The campaign has not been played in one go. Multiplayer is not supported.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -1,3 +1,4 @@
-**Problem.** Every level has a route, but a few still kill the player too often, and some commands do nothing.
+**Problem.** Every level of missions 1 to 11 and every visit to the Enterprise has a recorded route to its exit, but
+many of the routes are for a player who can't die, a few levels still kill too often, and some commands do nothing.
 
-**Change.** The remaining weak levels, unplayed content and small gaps are worked off one by one.
+**Change.** The weak levels (#10, #11), small gaps (#12) and unplayed content (#13) are worked off one by one.
```
