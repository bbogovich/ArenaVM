---
id: SCR-EF-02.CR-2
target: SCR-EF-02
kind: revision
version: pending
date: 2026-12-29
issue: "#78"
summary: The skill page offers four choices, the cadet's first (#78)
pins: [definition@0.6.1]
from: bb45b682fda3
to: 7eee36b89721
---

## Clauses

@ E3 edit
~ skills | the names and notes of the game's own button texts, "Easy", "Medium", "Hard" where the data has none | [-three-]{+four+} rows, easiest [-first,-]{+first (the cadet's choice where the data has it),+} each a name with its note under it
@ E4 edit
~ selected skill | the [-skill-]{+choice+} played or [-chosen-]{+made+} last, at first [-the second-]{+CHALLENGING+} | its name in yellow, the others light grey
@ S1 edit
~ populated: [-three-]{+four+} skills, one of them selected

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -5,2 +5,6 @@
   VStack(alignment: .leading, spacing: 12) {
+    VStack(alignment: .leading) {
+      Text("EASY")
+      Text("FOR CADETS").foregroundStyle(.secondary)
+    }
     VStack(alignment: .leading) {
```
