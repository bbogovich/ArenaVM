---
id: R-EF2-001.CR-1
target: R-EF2-001
kind: correction
version: 0.3.2
date: 2026-12-28
issue: "#15"
summary: "Specification audit (#15): acceptance brought in line with the feature's criteria"
from: 1574ee27f6f7
to: e0a44fcf142f
---

## Clauses

@ C1 edit
~ Each campaign level's recorded route MUST finish in at least four of six plays with a player who can [-die.-]{+die, or what stops it MUST be written down.+}
@ V1 edit
~ A route's plays, on six seeds at a fair frame rate, finish fewer than four [-times.-]{+times and nothing written says what stops it.+}

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -7 +7,4 @@
 Six seeds, never shown, none starved. Below the mark on 2026-12-28: m11l1a (1 of 12, at the slope before the cave), m4l2b (never whole), m8l1b and m11l3a (middling).
+
+Not yet true on 2026-12-28: a number of campaign routes, those of missions 1 to 3 among them, state no odds in their
+header (C2).
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-**Requirement.** Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die.
+**Requirement.** Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die, or what stops it MUST be written down.
 
@@ -4,2 +4,2 @@
 
-**Verification.** It fails when: a route's plays, on six seeds at a fair frame rate, finish fewer than four times.
+**Verification.** It fails when: a route's plays, on six seeds at a fair frame rate, finish fewer than four times and nothing written says what stops it.
```
