**Requirement.** Enemies see, move, fight and die.

**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points, which are places to take cover, are not used yet (#80).

**Verification.** It fails when an enemy in plain sight does nothing.

**As built.** A spawner that has brought its last character sets off its `target`, and that character's death sets off
the spawner's `closetarget` in place of its own target (read from the game's program without running it).
