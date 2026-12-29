**Requirement.** MD3 models placed in a map MUST draw with their skins, at their first frame, or going
round their frames where the map marks them as animated.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it; the player or
a shot goes through one that should be solid; or a broken one looks whole.

**As built.** No map names a frame. A `misc_model_breakable` whose spawn flags have 2 and whose model has several
frames goes round them, ten a second (both assumed from the data). Weapons and ammunition that the game's item list names
draw too, let down to the floor. A `misc_model` isn't drawn again: the map compiler has built it into the world.
Placed models take the light the map keeps for things that aren't part of it.

A `misc_model_breakable`'s spawn flags and keys say whether it is solid, can be harmed or used, and what is left of it: its
version named `_d1`, or nothing. One that use changes would show a version named `_u1`, which no map asks for and the data
doesn't have. The stations always stand in the way. A turret is drawn in three parts; how it aims, fires and breaks is
R-EF-010. The meanings were read from the game's program without running it. Assumed: which of three barrels stands
where, that a barrel set off breaks. What breaks throws
chunks of its `material`, or its own `_c1` piece, which fall, bounce and are gone after two seconds, and shows the
game's explosion ball, sparks and smoke unless spawn flag 2048 quiets it. `target3`, which the game fires when
a broken breakable is used, isn't built: no map sets it. Assumed: the number, size, speed and life of what is thrown;
that a barrel only explodes.

A `func_breakable` is gone when its health is spent (10 where its map gives none) or something sets it off. It sets off
its targets, does the harm its map gives round it, and throws chunks of its `material`, more and larger the larger it
is, away from whoever broke it; material 2 gives only sparks. What its spawn flags mean was worked out from how the maps
use them. Assumed: the flags, the health without a key, and the number, size and speed of the chunks.

A turret's shot is drawn from the images the game's program names for its make: sprites made anew each frame and a tail
back along its flight. They were read without running it. Assumed: how sizes and brightness that the program picks at
random spread between frames.

A `misc_model_stasis_control_switch` answers the player's hand once, unless spawn flag 1 leaves it to be set off by
name. Menders (`ambient_etherian_fixits`) are fireflies that rest about their place, fly to what is broken within 1,024
units and in sight, and make it whole after a second and a half; that sets off its `target2`. Fireflies on a path
(`ambient_etherian_fliers`) set off their `target2` when shot. All read from the game's program without running
it. Assumed: how the lights look and move, and that fireflies leave alone a player who shoots at them.
