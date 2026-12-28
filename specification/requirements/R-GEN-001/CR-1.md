---
id: R-GEN-001.CR-1
target: R-GEN-001
kind: correction
version: 0.2.1
date: 2026-12-28
issue: "#1"
summary: "as built (#1): the entry point exception is src/main.rs calling a game's run; C4, the listed counts may only shrink"
from: 00d04d3d79ba
to: 9c19e1be6d0e
---

## Clauses

@ C1 edit
~ Source files outside `src/games/` MUST NOT name anything inside a game's package, except {+that +}the entry point [-that-]{+`src/main.rs`+} [-starts-]{+may call+} a{+
~ game's+} [-game.-]{+`run`.+}
@ C4 insert after C3
+ While shared files still name a game, the boundary check MUST fail when a file's count of namings is
+ above or below the count listed for it.
@ V1 edit
~ A search of the shared files for a game's package finds nothing but the entry [-point.-]{+point's call of `run`.+}

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -3,6 +3,8 @@
 title: A shared file that names a game fails the gate
-verifies: [C1, C3]
+verifies: [C1, C3, C4]
 ---
 
-`tools/check_boundaries.py` lists every shared file naming `games::<game>`; run by `scripts/check.sh`. A fixture file that names one is reported.
-Until the last case is gone the check holds a list of the remaining files, which may only shrink.
+`tools/test_check_boundaries.py`, run by the `boundaries` part of `scripts/check.sh` before
+`tools/check_boundaries.py` itself. A fixture file that names a game is reported with its line; each form
+of naming is counted and comments and text are not; `src/main.rs` may call `run` and nothing else; a
+count above or below the list fails; and the committed list is what the source holds.
--- a/prose.md
+++ b/prose.md
@@ -1,2 +1,2 @@
-**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except the entry point that starts a game.
+**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a game's `run`.
 
@@ -4,2 +4,10 @@
 
-**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point.
+**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point's call of `run`.
+
+**What counts as naming.** `tools/check_boundaries.py` reads every Rust file of the crate outside
+`src/games/`, leaving comments and text aside. A naming is a path into a package (`games::alice`,
+`super::games::ef2`, a member of a `use games::{…}` group), a particular `GameId::` variant, a file path
+into a package (`#[path]`, `include_str!`), or a renaming or glob import of `games` or `GameId`, which
+would hide the rest. A package is any folder or module of `src/games/` but `mod.rs`, where the game
+profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. The
+remaining namings are listed, per file, in `tools/boundary_offenders.py`.
```
