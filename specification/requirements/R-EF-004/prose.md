**Requirement.** Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.

**Rationale.** It serves F-EF-2.

As built (#9), the scripts run without characters: a character's lines are heard, and what else a script asks of one is counted and
passed over, a walk or a held pose as one second (assumed). Characters are R-EF-006's.

As built (#56), cameras also go along tracks of the map's corners, keep their distance on them and fly recorded flights (`.rof` files);
things fly recorded flights too. One flight a script names, `forgeboss/roff/seed_falling1`, isn't in the game's data: it is said
and passed over.

As built (#55, #63), a door's `team` and `soundset`, a script's move of a door, the sound sets and sound groups of triggers, the world and
speakers, a trigger's facing flag, `trigger_hurt`'s keys, a counter's `target2` and a `func_usable`'s hand use, wait and health do as the
maps' keys say. A door turned by a script is still reported and skipped. The hand and the facing are asked of the player only, and the
brushes marked for the hand name nothing to run.

As built (#57), objectives, tactical notes, mission text, a mission's failure, the music, the delayed script and slowed time follow
the scripts, and Tab lists the objectives. The films are Bink, which ArenaVM can't decode yet: a script that plays one goes on without
it. Console commands, loading a game, the closing credits and the colours of texts are said once and passed over.

As built (#58), the skill is asked when a map is started (R-EF-001). The three flags of a map's entities that leave one out apply to
every entity: placed models, characters and spawners, items and brushes. Over the 104 maps they leave out 600 entities on easy, 357
on medium and 164 on hard. One level's scripts ask for the skill. How the skill changes damage and aim is not done here (#44).

**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
elsewhere than its script says, or a script stops
for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change.
