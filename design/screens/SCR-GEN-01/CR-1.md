---
id: SCR-GEN-01.CR-1
target: SCR-GEN-01
kind: revision
version: pending
date: 2026-12-29
issue: "#58"
summary: "as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there"
pins: [definition@0.6.1]
from: a07e23acd89a
to: 6c6586a99ae2
---

## Clauses

@ E3 edit
~ map list |{+ in a game that asks for the skill and has its campaign's first map, "New Game" first; then+} every map in the data, those in folders with their path | one name a row, as many as fit, scrolled to keep the selected one near the middle; a click opens a row
@ S1 edit
~ populated: every map, the first{+ row+} selected; opened from a map, that map is selected
@ I3 replace
- Enter or a click → the map loads (SCR-GEN-02)
+ Enter or a click → the map loads (SCR-GEN-02); in a game that asks for the skill, the skill is asked first (SCR-EF-02), "New Game" standing for the campaign's first map; from the backquote key no skill is asked

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -5,2 +5,3 @@
   VStack(alignment: .leading, spacing: 6) {
+    Text("New Game (first Elite Force)")
     Text("folder/map_one")
```
