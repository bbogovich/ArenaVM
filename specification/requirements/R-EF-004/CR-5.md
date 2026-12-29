---
id: R-EF-004.CR-5
target: R-EF-004
kind: revision
version: 0.10.16
date: 2026-12-29
issue: "#58"
summary: "as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there"
from: 12adc0ecc82f
to: d1737739d404
---

## Clauses

@ C10 insert after C9
+ What a map's entity flags leave out on the skill being played MUST be absent, a script asking for the skill MUST be told it, and a level change or a saved game MUST keep it, a save without one meaning medium.

## Files

```diff
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,9 @@
+---
+id: TC-4
+title: The skill
+verifies: [C10]
+---
+
+A unit test starts a made-up level on each skill: what its flags leave out is absent, a script is told the skill, and it is in the
+saved game; a save without one is medium. The level script check over the data counts what each skill leaves out,
+and two captures of one view of `_holodeck_proton` show a guard absent on easy and there on hard.
--- a/prose.md
+++ b/prose.md
@@ -20,2 +20,6 @@
 
+As built (#58), the skill is asked when a map is started (R-EF-001). The three flags of a map's entities that leave one out apply to
+every entity: placed models, characters and spawners, items and brushes. Over the 104 maps they leave out 600 entities on easy, 357
+on medium and 164 on hard. One level's scripts ask for the skill. How the skill changes damage and aim is not done here (#44).
+
 **Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
```
