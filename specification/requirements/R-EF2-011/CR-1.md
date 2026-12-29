---
id: R-EF2-011.CR-1
target: R-EF2-011
kind: revision
version: 0.11.20
date: 2026-12-29
issue: "#102"
summary: "as built (#102): a breaking brush throws the pieces its map lists"
from: 8014e16c8b96
to: f3c6acf1df78
---

## Clauses

@ C2 insert after C1
+ A breakable brush whose map lists pieces for it (`debrismodel`) MUST throw them from within it as it breaks, and they
+ MUST be gone a few seconds later.
@ V1 edit
~ The effect plays away from the brush, or outside the [-level.-]{+level, or a brush whose map lists pieces throws none.+}

## Files

```diff
--- /dev/null
+++ b/TC-2.md
@@ -0,0 +1,10 @@
+---
+id: TC-2
+title: A brush whose map lists pieces breaks
+verifies: [C2]
+---
+
+`a_brush_throws_what_its_map_lists` in `src/games/ef2/debris.rs`: the models the keys and flags name, how many, and a throw
+that grows with `severity` within its limits. `pieces_start_in_the_box_and_go_in_time` in `src/arena/script/fx/debris.rs`:
+the pieces start inside the brush, move, bounce and are gone. In the game, breaking a brush of `m4l1a-attrexian_station`
+shows its pieces.
--- a/prose.md
+++ b/prose.md
@@ -9 +9,5 @@
 **Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.
+
+**Pieces.** A map's breaking brush can list piece models in `debrismodel`; the flags add metal or rock pieces, `amount` says how
+many of each and `severity` how hard they are thrown. Nothing was thrown before (issue #102). How long a piece lies, how fast it
+falls and how it bounces are **assumed**.
```
