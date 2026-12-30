---
id: R-EF2-011.CR-2
target: R-EF2-011
kind: revision
version: pending
date: 2026-12-30
issue: "#110"
summary: Breaking brushes go off over a time, harm and shake the view; exploding walls fly off
from: f3c6acf1df78
to: 4a41e9652610
---

## Clauses

@ C1 edit
~ The effect a breakable brush gives when it breaks MUST play [-at-]{+inside+} the [-middle of-]{+box+} the brush{+ fills+} where it then stands, with{+
~ or+} [-or
~ -]without an origin of its own, moved or not.
@ C3 insert after C2
+ A breakable brush of Elite Force II MUST go off again every `wait` seconds until its `duration` is over, from another
+ place in its box each time, with its effect and its pieces.
@ C4 insert after C3
+ Each explosion MUST harm those near it by the brush's `dmg`, less with distance, and none where `dmg` is 0.
@ C5 insert after C4
+ A breakable brush whose map asks for an earthquake MUST shake the view once as it breaks.
@ C6 insert after C5
+ A breakable brush its map does not mark as shown MUST NOT be seen or stand in the way before it breaks, unless it has
+ health to be shot away.
@ C7 insert after C6
+ An exploding wall MUST come off when set off or hit hard enough at once, fly the way its map says, harm what it
+ touches, and explode and be gone where it meets the level.

## Files

```diff
--- a/TC-1.md
+++ b/TC-1.md
@@ -6,3 +6,2 @@
 
-`a_brush_breaks_where_it_is_drawn` in `src/arena/script/world.rs`: the effect plays at the brush's middle, and at the moved middle
-once the brush has moved.
+`a_brush_breaks_where_it_is` in `src/arena/script/breaking.rs`: the effect plays inside the brush's box, where the brush has moved to.
--- /dev/null
+++ b/TC-3.md
@@ -0,0 +1,9 @@
+---
+id: TC-3
+title: A brush goes off over a time
+verifies: [C3, C4, C5, C6]
+---
+
+Unit tests in `src/arena/script/breaking.rs`: `a_brush_goes_off_again_until_its_time_is_over` (five times in a second, each elsewhere in the
+box, with its harm and its pieces), `a_brush_told_to_does_no_harm_or_makes_no_explosion` and `a_brush_shakes_the_view_once_if_its_map_asks`;
+`a_script_gives_a_brush_another_explosion`; and `an_exploding_object_does_what_its_map_says` in `src/games/ef2/breaks.rs` for the figures and for what starts unseen.
--- /dev/null
+++ b/TC-4.md
@@ -0,0 +1,10 @@
+---
+id: TC-4
+title: A wall comes off and flies
+verifies: [C7]
+---
+
+`an_exploding_wall_flies_until_it_meets_the_world` in `src/arena/script/breaking.rs`: hits of 59 do nothing, one of 60 sends it flying, it
+touches the player, and it explodes in front of the wall it meets. `an_exploding_wall_flies_the_way_its_map_says` in
+`src/games/ef2/breaks.rs`. In the game, the wall of
+`secret3` comes off as the lurker breaks in.
--- a/prose.md
+++ b/prose.md
@@ -13 +13,17 @@
 falls and how it bounces are **assumed**.
+
+**Going off** (issue #110, read from the game's program without running it). A `func_explodeobject` goes off at once and then
+every `wait` seconds (.25; flag 2 varies that by `random`, .25) until `duration` (1) is over: five times with nothing said. Each time
+it bursts at a random place in its box, throws `amount` pieces, the first from that place, and harms by `dmg` (120; 0 in 78 of the 113)
+within `radius`, or `dmg` and 60 more. Its effect is `doexplosion`, or the game's `fx_explosion.tik`; flag 16 leaves it out, harm and all, where
+neither the map nor a script (`doexplosion`, for `bigBang` of `m4l1a-attrexian_station`) names one. Flag 8 makes explosions and pieces a quarter to the whole of `scale` in size. Flag 4 has it shown before it breaks.
+Flag 128 means the pieces don't block anybody; pieces never do here (**assumed** for those without it). One brush asks for the earthquake.
+
+**Exploding walls** (14 of them: 13 in `m1l2c-borg_sphere`, which its script takes away the moment they burst, so that only the one in
+`secret3` is seen to fly). One hit of at least its health (60) sets it off; lesser ones do
+nothing. It explodes (harm 10), flies at `base_velocity` with up to 140 either way on each axis, turning if flag 1 is set, harms what it touches by
+10 each twentieth of a second, and explodes again on the level. That one still inside the wall it was part of passes out of it first, and that it
+meets the level with its middle, are **assumed**. What it touches isn't pushed.
+
+**Not in any map**, so not built: `setsound`, tag-spawned parts, the earthquake's own figures, flag 1 of a `func_explodeobject`; for walls, coming to
+rest instead of exploding, `land_angles`, `land_radius`, `random_velocity`, `anglespeed` and flags 32, 64 and 128.
```
