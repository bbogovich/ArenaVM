**Requirement.** Enemies see, move, fight and die.

**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points are places to shoot from and to take cover (#80).

**Verification.** It fails when an enemy in plain sight does nothing.

**As built.** Medics treat the player and themselves, never another of the crew: the game's program knows no other patient (#106).
A spawner that has brought its last character sets off its `target`, and that character's death sets off
the spawner's `closetarget` in place of its own target (read from the game's program without running it).
