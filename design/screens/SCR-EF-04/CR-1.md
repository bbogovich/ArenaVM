---
id: SCR-EF-04.CR-1
target: SCR-EF-04
kind: revision
version: pending
date: 2026-12-29
issue: "#78"
summary: The skill page offers four choices, the cadet's first (#78)
pins: [definition@0.6.1]
from: 6cd355b2a052
to: ddb8eb1be644
---

## Clauses

@ S3 edit
~ skill: the game's [-three-]{+four+} skill names as [-buttons,-]{+buttons (EASY for cadets first),+} each with its note under it, and BACK

## Files

```diff
--- a/mockup.mockitdown
+++ b/mockup.mockitdown
@@ -15 +15,19 @@
 }
+
+// The choice of skill after NEW GAME (S3)
+ZStack(alignment: .topLeading) {
+  Color.black.frame(width: 640, height: 480)
+  Text("NEW GAME").font(.title).foregroundStyle(.orange).offset(x: 500, y: 14)
+  RoundedRectangle(cornerRadius: 8).stroke(Color(red: 0.31, green: 0.27, blue: 0.38), lineWidth: 12).frame(width: 380, height: 196).offset(x: 100, y: 196)
+  Group {
+    Text("EASY").font(.caption).bold().foregroundStyle(.black).frame(width: 138, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.44, green: 0.34, blue: 0.6))).offset(x: 223, y: 208)
+    Text("FOR CADETS").font(.caption2).foregroundStyle(.yellow).frame(width: 336).offset(x: 120, y: 228)
+    Text("NORMAL").font(.caption).bold().foregroundStyle(.black).frame(width: 138, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.44, green: 0.34, blue: 0.6))).offset(x: 223, y: 256)
+    Text("FOR BRIDGE CREW").font(.caption2).foregroundStyle(.yellow).frame(width: 336).offset(x: 120, y: 276)
+    Text("CHALLENGING").font(.caption).bold().foregroundStyle(.black).frame(width: 138, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.44, green: 0.34, blue: 0.6))).offset(x: 223, y: 304)
+    Text("FOR SEASONED OFFICERS").font(.caption2).foregroundStyle(.yellow).frame(width: 336).offset(x: 120, y: 324)
+    Text("DIFFICULT").font(.caption).bold().foregroundStyle(.black).frame(width: 138, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.44, green: 0.34, blue: 0.6))).offset(x: 223, y: 352)
+    Text("ONLY FOR THE MOST EXPERIENCED VETERANS").font(.caption2).foregroundStyle(.yellow).frame(width: 336).offset(x: 120, y: 372)
+  }
+  Text("BACK").font(.caption).bold().foregroundStyle(.black).frame(width: 130, height: 18, alignment: .leading).background(Capsule().fill(Color(red: 0.44, green: 0.34, blue: 0.6))).offset(x: 129, y: 430)
+}
```
