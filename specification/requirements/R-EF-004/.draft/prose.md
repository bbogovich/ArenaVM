**Requirement.** Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.

**Rationale.** It serves F-EF-2.

As built (#9), the scripts run without characters: a character's lines are heard, and what else a script asks of one is counted and
passed over, a walk or a held pose as one second (assumed). Characters are R-EF-006's.

As built (#56), cameras also go along tracks of the map's corners, keep their distance on them and fly recorded flights (`.rof` files);
things fly recorded flights too. One flight a script names, `forgeboss/roff/seed_falling1`, isn't in the game's data: it is said
and passed over.

**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
elsewhere than its script says, or a script stops
for good at a wait or after a load.
