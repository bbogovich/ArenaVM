---
id: R-EF-001.CR-1
target: R-EF-001
kind: revision
version: 0.10.16
date: 2026-12-29
issue: "#58"
summary: "as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there"
from: 2b39186b15dc
to: 78b850e30996
---

## Clauses

@ C4 insert after C3
+ A map started from that list MUST be asked its skill first, by the names the data gives the skills, and "New Game" above the maps MUST start the campaign's first one.

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,8 @@
+---
+id: TC-3
+title: New Game and the choice of skill
+verifies: [C4]
+---
+
+A unit test puts "New Game" above made-up maps, or not where the first map is missing. Counted runs on the data show the list with
+"New Game" selected and, for a named row, the three skills.
--- a/prose.md
+++ b/prose.md
@@ -4,2 +4,6 @@
 
+As built (#58), the list's first row is "New Game", which starts `borg1`, and every start from the list asks for the skill. The names are
+those of `ext_data/sp_buttontext.dat`, paired with the three skills by their order (assumed). The data's fourth, "EASY, FOR CADETS",
+is not offered. `--map`, a loaded save and the developer list don't ask.
+
 **Verification.** It fails when: the app opens a map unasked, or shares a folder with another game.
```
