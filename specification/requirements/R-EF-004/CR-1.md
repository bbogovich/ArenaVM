---
id: R-EF-004.CR-1
target: R-EF-004
kind: correction
version: pending
date: 2026-12-28
issue: 9
summary: "As built (#9): scripts run before there are characters or models, are never held up by a character, and go on after a load"
from: 4e061d42e318
to: cc4309627215
---

## Clauses

@ meta.requires
- [R-EF-003]
+ [R-EF-001]
@ C4 insert after C3
+ What a script asks of a character MUST NOT hold the script up while the character can't do it.
@ C5 insert after C4
+ A level saved in the middle of a script MUST go on from there when loaded.
@ V1 edit
~ A script of the game's data can't be read, or a scripted door or scene doesn't [-happen.-]{+happen, or a script stops for good at a wait or after a load.+}

## Files

```diff
--- a/TC-2.md
+++ b/TC-2.md
@@ -3,5 +3,5 @@
 title: Running
-verifies: [C2, C3]
+verifies: [C2, C3, C4, C5]
 ---
 
-Unit tests run small made-up scripts; the tutorial's first scripted events are played unseen.
+Unit tests run small made-up scripts, one of them saved and loaded half way; the tutorial's first scripted events are played unseen.
--- a/prose.md
+++ b/prose.md
@@ -4,2 +4,6 @@
 
-**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen.
+As built (#9), the scripts run without characters: a character's lines are heard, and what else a script asks of one is counted and
+passed over, a walk or a held pose as one second (assumed). Characters are R-EF-006's.
+
+**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a script stops
+for good at a wait or after a load.
```
