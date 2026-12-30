**Requirement.** Compiled ICARUS scripts (`.ibi`) MUST be read, and every command in the data identified.

**Rationale.** It serves F-EF-2.

As built (#9), the scripts run without characters: a character's lines are heard, and what else a script asks of one is counted and
passed over, a walk or a held pose as one second (assumed). Characters are R-EF-006's.

As built (#56), cameras also go along tracks of the map's corners, keep their distance on them and fly recorded flights (`.rof` files);
things fly recorded flights too. One flight a script names, `forgeboss/roff/seed_falling1`, isn't in the game's data: it is said
and passed over.

As built (#55, #63), a door's `team` and `soundset`, a script's move of a door, the sound sets and sound groups of triggers, the world and
speakers, a trigger's facing flag, `trigger_hurt`'s keys, a counter's `target2` and a `func_usable`'s hand use, wait and health do as the
maps' keys say. The hand and the facing are asked of the player only, and the
brushes marked for the hand name nothing to run.

As built (#57), objectives, tactical notes, mission text, a mission's failure, the music, the delayed script and slowed time follow
the scripts, and Tab lists the objectives. The films are Bink, which ArenaVM can't decode yet: a script that plays one goes on without
it. Console commands, loading a game, the closing credits and the colours of texts are said once and passed over.

As built (#58), the skill is asked when a map is started (R-EF-001). The three flags of a map's entities that leave one out apply to
every entity: placed models, characters and spawners, items and brushes. Over the 104 maps they leave out 600 entities on easy, 357
on medium and 164 on hard. One level's scripts ask for the skill. How the skill changes damage and aim is not done here (#44).

As built (#71), a door none of whose team has a `targetname` or health, and without spawnflag 128, opens for the player or a walking
character who touches the volume round its team (120 units each side of the thin way). With spawnflag 16 it opens only for one within
72 units of its middle who is going at it, or within 32. Speed is 400 and wait 2 s unless keyed (0 is 2, below 0 stays open; spawnflag
8 stays open), damage 2; spawnflag 1 starts open, 4 crushes, 32 is locked. These are read from the game's library, not seen in the game;
that spawnflag 32's security clearance is never held is assumed, as is that a name on any door of a team counts for all of it. Opening
doors aren't held up by anyone. A counter's
`bouncecount` isn't read by the game either, and no map has a `trigger_hurt` with `wait` below 0.

As built (#76, #77), a script's turn of a door turns its solid shape and what is drawn alike. A door's `target` is its team's first
door's and is fired only as it opens from shut; `opentarget` and `closetarget` are fired by each leaf that has them. A `delay` is
whole seconds (`.5` is none) and every call begins it again, so a delayed door with a volume of its own opens only that long after
the volume is left. A `trigger_multiple` with a `target2` takes no notice of `wait`, and any touch while it waits puts it off; here
a touch counts only where the trigger would count it (facing its way, or at it for one worked with the use key), where the game
counts any. These rules are read from the game's library, not seen in the game. No door of any map has `health`, so it is not read;
only the tour's maps have a door with spawnflag 32. The target of `_holodeck_proton`'s lift trigger is the lift; `forge5`'s
`target2` names nothing in the map.

As built (#84), Esc, a controller's Start or a drive's `skip` runs a scene fast, and once more sets it back to its own speed. The
game does so on one of the player's buttons (probably Use, assumed), and neither plays nor waits for the voices of the skipped
part; here they are waited for, in the fast time, so that the end is the unskipped scene's. Characters on an endless round are
elsewhere on it, as the scene lasts a fraction of a second longer in its own time. Read from the game's library, not seen in the game.

As built (#86), how far a door or lift goes is measured on its model's bounds, a unit wider each way, not on its solid brushes: a
lift of which only the floor is solid now travels its whole height. A `lip` longer than the model is a distance below nothing, and
the door goes the other way: `forge5`'s lift to `t62` starts open 176 units up. A change for this game only; the other games'
movers still go by their solid parts. Whoever stands on a door or lift is moved with it, unless that would put them inside
something; before, a lift going up passed through them. Read from the game's library and engine, not seen in the game.

As built (#88), characters stand on a door, lift or script's mover as the player does: those on it as it starts to move are moved
with it, several at once, the dead with them, and one who walks on or off it joins or leaves. A character the world is in the way of
is tried straight up or down, and else stays. A door or lift going by itself goes back from a living character it would go into: one
it couldn't carry up, or one under it as it comes down to open, who is not harmed; one that closes on a character does as before. The
dead it passes. A mover a script is taking somewhere goes on, and may pass through a character it can't take. That the lift goes back
from under without harm is assumed.

As built (#70), the 21 films of the game's data are shown where the scripts ask for them, by ArenaVM's own reader of their
format (Bink, the one version and size range these films have). The larger picture of the two the data has of each is used. The
game stands still meanwhile, as in the original, and its sounds are silent. Of the two sound tracks `st_04` has, the first is played (assumed).
Esc or a controller's Start skips a film, as it does a scene (assumed); the 1.2 seconds are the original's. A fade set just after
the film in the same step of a script counts for it. How the game plays its films is read from its programs, not seen in the game.

As built (#94), a player's start of the first Elite Force shows `video/eflogo` before the list of maps, as the original does when
it is given no command to carry out. New Game has no film of its own in the original: it goes to the first map, and `video/intro`
is asked for by a script of `voy1`, which #70 covers. The fades are the two settings the original keeps for the whole session, so
they hold over a change of level; that its saved games hold them is assumed. `ARENAVM_FILMS=1` shows the start film in a run that
would not.

As built (#93), stasis doors, platforms, trains, timers and bobbing, turning and swinging brushes work, in the maps for several
players too. All were solid and drawn before, and did nothing. What each key does, and its value when unset, is read from the game's
library, not seen in the game. A stasis door looks every 2 s whether anyone is within 128 units of its middle before it comes back.
Its `wait` and `angle` aren't read by the game either. Platforms go 200 units a second and harm by 2 unless keyed; trains 100;
a bob takes 4 s and is 32 units; a turning brush does 100 degrees a second; a swing is 30 degrees either way, slower the longer the
brush. Assumed: a train waits, without harm, for one in its way; a bobbing brush harms by its `dmg` and goes on; turning and swinging
ones harm nobody. `dn4`'s one platform is named, and nothing in the map or its scripts names it, so it stays down, out of sight below the floor.

As built (#104), what a script waits for when it sets an animation is what the game's library counts, read there and not seen in the
game: the clip once through, also one that goes round; a hold set after it in place of the clip, one below 0 until something else is
played; and nothing for a clip the model lacks. Only a task waited for holds a script up, never the setting itself. Assumed: a hold
of 0 is over at once; a character without its model is waited for a second at most. A script that goes round without ever waiting
still stops after 256 commands a tick, and its commands are no longer written down one by one until it waits again.

As built (#107), 37 triggers in 13 maps say with `NPC_targetname` which character they are for. They were
called so themselves until then, so that a script's walk for the character went to the trigger and was over at once, but to the
character after a load. Whom each lets set it off is told under #111. A saved game holds who bears each name, in order, and who
waits to come unseen; one without works both out as before.

As built (#111), a `trigger_once` or `trigger_multiple` answers whom the game's library lets set it off, read there and not seen in the
game. Living characters set triggers off as the player does, standing too, and most triggers of the maps say nothing of whom they
are for. The player goes by the name `Munro`. The side is looked at first; with flag 1 the name isn't looked at. One that wants to be faced
looks at which way the character faces. Assumed: a character never sets off a trigger worked with the use key (flag 4) or by
firing in it (flag 8, which isn't honoured for the player either: he only has to walk in). Two triggers with a second target are the player's alone, and here
only he puts it off, where the game counts anyone. Other volumes, such as `trigger_hurt` and `trigger_teleport`, still answer the player alone.

As built (#113, #115), what follows is read in the game's library, not seen in the game. Whoever dies without a script for it ends
all their scripts; until then the scripts of the dead ran on. A face has up to four looks beside the plain one (eyes shut, frowning,
both, a third) where the data has skins for them, and a script gives their time in seconds. `SET_WIDTH` and `SET_PLAYER_WIDTH` are the
same. `SET_DYAW` is refused by one who has an enemy. `SET_STARTFRAME`, `SET_ENDFRAME` and `SET_LOOP_ANIM` do nothing to a character.
`SET_NO_RESPONSE` keeps back only the player's line, since nobody without a script answers yet; the game also moves one who leans to
the side, which isn't done, and moves mouths with the voice (#117). Assumed: the colours and the shape's growth of a teleporter's
glow, the look and the start of the hidden gun's shot, a twentieth of a second for a frame, and that the head alone tilts. One told
something before they are called never hears it, as in the game.

**Verification.** It fails when: a script of the game's data can't be read, or a scripted door or scene doesn't happen, or a scene is shown from
elsewhere than its script says, or a script stops
for good at a wait or after a load, or a door, sound, trigger or usable brush of a map ignores its keys, or an objective a script sets isn't listed or is lost over a save or a level change. It also fails when a script's turn leaves a door as it was, when a door or a trigger doesn't fire what its keys name as it opens,
shuts or is left alone, when a delayed door opens at once, when a door meant to open on approach doesn't, or a locked door or one a trigger, button or script opens opens by itself. It fails too when a skipped scene ends otherwise than the unskipped one. It fails when a door or lift goes
another distance than its model's size asks, or a lift leaves behind whoever stands on it. It fails when a character a lift can't take is put into a wall or floor, or a
lift goes on into a living one.
It fails when a film isn't shown to its end or holds its script up for good, or a damaged one stops the game.
It fails when a stasis door, platform, train, timer, or bobbing, turning or swinging brush stays still, does other than its keys say, or is elsewhere after a load.
It fails when a script goes on before the animation it waits for is over, or waits for ever for one that can't end.
It fails when the dead go on with their scripts, or a face, a lean, a width, a teleporter's glow, a beam, a hidden gun or a model's frames don't do as they are told.
