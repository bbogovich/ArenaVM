---
id: R-EF-004.CR-4
target: R-EF-004
kind: revision
version: 0.10.13
date: 2026-12-29
issue: "#57"
summary: "as built (#57): objectives, mission text, music, delayed script and slowed time follow the scripts"
from: a3d14eba0eca
to: 12adc0ecc82f
---

## Clauses

@ C8 insert after C7
+ Objectives, tactical notes and mission text MUST show as the scripts set them, and objectives MUST be kept in a saved game and between levels.
@ C9 insert after C8
+ The music, a script set for later and the slowing of time MUST follow the scripts.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from elsewhere than its script says, or a script stops for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its [-keys.-]{+keys, or an objective a script sets isn't listed or is lost over a save or a level change.+}

## Files

```diff
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,12 @@
+---
+id: TC-3
+title: Objectives, texts, music and time
+verifies: [C8, C9]
+---
+
+Unit tests run small made-up scripts and files: objectives and notes are shown, completed, failed, hidden and cleared, and kept in a
+save and over a level change; texts are looked up, wrapped and scrolled; a level's piece of music and a `target_play_music`'s are asked
+for; a delayed script runs or is called off; time is slowed. Unseen plays show, by log or capture: `borg1`'s opening with its scroll
+text, music and objectives, listed again from a saved game and carried into `borg2`; an objective succeeded there; `forge3`'s trigger
+message; and, by running their scripts from an edited save, the new-area text on `voy6`, the failure text on `_brig`, the music change
+and slowed time on `borg3` and the delayed script on `voy13`. No map sets off its one `target_print`: unit test only.
--- a/prose.md
+++ b/prose.md
@@ -16,4 +16,8 @@
 
+As built (#57), objectives, tactical notes, mission text, a mission's failure, the music, the delayed script and slowed time follow
+the scripts, and Tab lists the objectives. The films are Bink, which ArenaVM can't decode yet: a script that plays one goes on without
+it. Console commands, loading a game, the closing credits and the colours of texts are said once and passed over.
+
 **Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
 elsewhere than its script says, or a script stops
-for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys.
+for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change.
```
