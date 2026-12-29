**Requirement.** MD3 models placed in a map MUST draw with their skins, at their first frame, or going
round their frames where the map marks them as animated.

**Rationale.** It serves F-EF-2.

**Verification.** It fails when: a placed model is missing, untextured or apart from where the map puts it.

**As built.** No map names a frame. A `misc_model_breakable` whose spawn flags have 2 and whose model has several
frames goes round them, ten a second (both assumed from the data). Weapons and ammunition that the game's item list names
draw too, let down to the floor. A `misc_model` isn't drawn again: the map compiler has built it into the world.
Placed models take the light the map keeps for things that aren't part of it.
