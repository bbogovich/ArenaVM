---
id: R-EF-002.CR-3
target: R-EF-002
kind: revision
version: 0.10.4
date: 2026-12-28
issue: "#48"
summary: "as built (#48): every Elite Force map gives footing; usable brushes are solid while there, and origin-brush models stand where they are drawn"
from: 6ddb746d5c2e
to: 94049c7da1c3
---

## Clauses

(none)

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,3 +6,3 @@
 
-`--arena-walk-check` on the GOG data; 101 of 104 pass on 2026-12-28. The three others drop the player through something the map puts under them: borg5 and dn2 through a `func_usable` platform, which is not yet solid, and dn8 through a lift whose collision is not yet placed at its origin. The maps where the data does not tell where play begins are listed in the code's `docs/games/ef/README.md`.
+`--arena-walk-check` on the GOG data; all 104 pass on 2026-12-28. The maps where the data does not tell where play begins are listed in the code's `docs/games/ef/README.md`.
 
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,7 @@
+---
+id: TC-4
+title: A usable brush is solid while it is there
+verifies: [C1, C2]
+---
+
+Unit test in `src/arena/script/usables.rs`: a `func_usable` is solid and drawn while it is there and neither once used away, spawn flag 1 starts one away, flag 8 keeps one as it is through a use, and another game's entity of that name or another class is left alone.
--- /dev/null
+++ b/TC-5.md
@@ -0,0 +1,7 @@
+---
+id: TC-5
+title: A brush with an origin brush stands where it is drawn
+verifies: [C1, C2]
+---
+
+Unit test in `src/bsp.rs`: an `IBSP` or `EF2!` model whose entity has an `origin` is moved there, its bounds, surfaces and brushes together, and a `FAKK` one stays as stored.
```
