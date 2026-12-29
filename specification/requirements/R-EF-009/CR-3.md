---
id: R-EF-009.CR-3
target: R-EF-009
kind: revision
version: 0.11.19
date: 2026-12-29
issue: "#103"
summary: The menu offers video, sound and credits pages; a shown setting takes effect at once and holds (#103)
from: 5bb12d1d3d13
to: c17cc3de199c
---

## Clauses

@ C10 insert after C9
+ The game's own menu MUST offer the video, sound and credits pages (SCR-EF-06, SCR-EF-07). A setting it shows
+ MUST take effect at once and be held over a restart, and it MUST offer no setting the engine can't obey.

## Files

```diff
--- /dev/null
+++ b/TC-6.md
@@ -0,0 +1,7 @@
+---
+id: TC-6
+title: Video, sound and credits in the menu
+verifies: [C10]
+---
+
+The menu built for Elite Force has Video and Sound under Configure and Credits on the main menu. Each setting changed there changes the store the engine reads and is read back from it after a restart; a slider moves by Left and Right. The credits read from the data list every section of the five groups, and with no library in the data there is no Credits button.
```
