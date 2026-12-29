---
id: R-EF-006.CR-2
target: R-EF-006
kind: correction
version: 0.10.18
date: 2026-12-29
issue: "#44"
summary: "as built (#44): what enemies come by and attack with, ten hits until the Borg adapt, the drives by name; characters hold their weapons; cover is #80"
from: 396d38aa726a
to: 9a50c41d8887
---

## Clauses

@ C5 insert after C4
+ A character MUST hold in its hand the weapon its kind, the map or a script gives it.

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,2 +6,2 @@
 
-Unit tests read a small made-up entry and animation list; others place characters, call them by a script, walk them, harm them and save them. Captures of five levels or more are looked at.
+Unit tests read a small made-up entry and animation list; others place characters, call them by a script, walk them, harm them, give and take their weapons, and save them. Captures of five levels or more are looked at.
```
