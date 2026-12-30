**Requirement.** A wall or door that is blown apart bursts where the player sees it.

**Rationale.** A brush's bounds are given in the level's own coordinates. The engine took them as measured from the brush's origin and
added the origin again, so the burst played at about twice the distance from the level's zero point, often outside the level (issue
#95). All 127 breakable brushes of the game's maps have an origin.

**Example.** A brush with its middle at (1032, 0, 48) and its origin at (1000, 0, 0) burst at (2032, 0, 48).

**Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.

**Pieces.** A map's breaking brush can list piece models in `debrismodel`; the flags add metal or rock pieces, `amount` says how
many of each and `severity` how hard they are thrown. Nothing was thrown before (issue #102). How long a piece lies, how fast it
falls and how it bounces are **assumed**.

**Going off** (issue #110, read from the game's program without running it). A `func_explodeobject` goes off at once and then
every `wait` seconds (.25; flag 2 varies that by `random`, .25) until `duration` (1) is over: five times with nothing said. Each time
it bursts at a random place in its box, throws `amount` pieces, the first from that place, and harms by `dmg` (120; 0 in 78 of the 113)
within `radius`, or `dmg` and 60 more. Its effect is `doexplosion`, or the game's `fx_explosion.tik`; flag 16 leaves it out, harm and all, where
neither the map nor a script (`doexplosion`, for `bigBang` of `m4l1a-attrexian_station`) names one. Flag 8 makes explosions and pieces a quarter to the whole of `scale` in size. Flag 4 has it shown before it breaks.
Flag 128 means the pieces don't block anybody; pieces never do here (**assumed** for those without it). One brush asks for the earthquake.

**Exploding walls** (14 of them: 13 in `m1l2c-borg_sphere`, which its script takes away the moment they burst, so that only the one in
`secret3` is seen to fly). One hit of at least its health (60) sets it off; lesser ones do
nothing. It explodes (harm 10), flies at `base_velocity` with up to 140 either way on each axis, turning if flag 1 is set, harms what it touches by
10 each twentieth of a second, and explodes again on the level. That one still inside the wall it was part of passes out of it first, and that it
meets the level with its middle, are **assumed**. What it touches isn't pushed.

**Not in any map**, so not built: `setsound`, tag-spawned parts, the earthquake's own figures, flag 1 of a `func_explodeobject`; for walls, coming to
rest instead of exploding, `land_angles`, `land_radius`, `random_velocity`, `anglespeed` and flags 32, 64 and 128.
