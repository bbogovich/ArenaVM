---
id: F-EF-2.CR-1
target: F-EF-2
kind: clarification
version: 0.3.1
date: 2026-12-28
issue: "#15"
summary: "Definition audit (#15): criteria and wording brought in line with what is built"
from: 7fe5eee89a7e
to: 4523d14bee07
---

## Clauses

@ AC1 replace
- A placed object or character of the game is drawn where the original draws it.
+ A census loads every MD3 and MDR model of the game's data, and placed models are seen where the map puts them in
+ captures of five levels.
@ AC3 insert after AC2
+ Every compiled level script of the game's data is read, and the tutorial's first scripted events happen.

## Files

```diff
--- a/prose.md
+++ b/prose.md
@@ -2,2 +2,3 @@
 
-**Change.** Built in stages: models, then level scripts, then the rules. Only the first two are queued.
+**Change.** Built in stages: models (#8), then level scripts (#9), then the rules. Only the first two are queued, and
+none of it is built yet.
```
