---
id: SCR-EF-04.CR-2
target: SCR-EF-04
kind: revision
version: pending
date: 2026-12-29
issue: "#103"
summary: The menu offers video, sound and credits pages; a shown setting takes effect at once and holds (#103)
pins: [definition@0.6.1]
from: ddb8eb1be644
to: 459c1d8c7be0
---

## Clauses

@ S1 edit
~ main: NEW GAME, LOAD GAME, CONFIGURE, {+CREDITS, +}EXIT PROGRAM, MAP LIST
@ I7 insert after I6
+ CREDITS → SCR-EF-07

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -8,2 +8,3 @@
     Text("CONFIGURE").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 129, y: 109)
+    Text("CREDITS").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 305, y: 86)
     Text("EXIT PROGRAM").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.65, green: 0.56, blue: 0.78))).offset(x: 305, y: 109)
```
