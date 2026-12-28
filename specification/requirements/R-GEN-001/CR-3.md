---
id: R-GEN-001.CR-3
target: R-GEN-001
kind: correction
version: 0.4.5
date: 2026-12-28
issue: "#4"
summary: "as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired"
from: 37f132916de6
to: 97b869588be0
---

## Clauses

@ C4 delete
- While shared files still name a game, the boundary check MUST fail when a file's count of namings is
- above or below the count listed for it.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -3,3 +3,3 @@
 title: A shared file that names a game fails the gate
-verifies: [C1, C3, C4]
+verifies: [C1, C3]
 ---
@@ -8,3 +8,3 @@
 `tools/check_boundaries.py` itself. A fixture file that names a game is reported with its line; each form
-of naming is counted and comments and text are not; `src/main.rs` may call `run` and nothing else; a
-count above or below the list fails; and the committed list is what the source holds.
+of naming is counted and comments and text are not; `src/main.rs` may call `run` and nothing else; and no
+file of the repository names a game.
--- a/TC-2.md
+++ b/TC-2.md
@@ -6,5 +6,5 @@
 
-`test_particular_game_identity` and `test_the_committed_list_is_what_the_source_holds` in
+`test_particular_game_identity` and `test_no_shared_file_names_a_game` in
 `tools/test_check_boundaries.py`, run by the gate: a particular game's identity tested in a shared file counts as naming
-it, and no such naming may be added. The rules read from the active game are exercised by the tests of
+it, which fails the check. The rules read from the active game are exercised by the tests of
 R-GEN-002.TC-1.
--- a/prose.md
+++ b/prose.md
@@ -11,3 +11,3 @@
 would hide the rest. A package is any folder or module of `src/games/` but `mod.rs`, where the game
-profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. The
-remaining namings are listed, per file, in `tools/boundary_offenders.py`.
+profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. No
+shared file is excused: any naming fails.
```
