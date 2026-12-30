---
title: ArenaVM Specification
spec_version: 0.11.24
status: draft
updated: 2026-12-30
page_id: HOME
---

# ArenaVM Specification

What the engine must do, one requirement per item, and the main modules and stored data they stand on. Much of what
is built is still described only by the implementation pages; it is added here as it is touched. Levels and game rules
are described once, in `docs/games/` of the code branch.

## Requirements

### R-GEN-001 — Shared code names no game

**Requirement.** Source files outside `src/games/` MUST NOT name anything inside a game's package, except that the entry point `src/main.rs` may call a game's `run`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: a search of the shared files for a game's package finds nothing but the entry point's call of `run`.

**What counts as naming.** `tools/check_boundaries.py` reads every Rust file of the crate outside
`src/games/`, leaving comments and text aside. A naming is a path into a package (`games::alice`,
`super::games::ef2`, a member of a `use games::{…}` group), a particular `GameId::` variant, a file path
into a package (`#[path]`, `include_str!`), or a renaming or glob import of `games` or `GameId`, which
would hide the rest. A package is any folder or module of `src/games/` but `mod.rs`, where the game
profiles are declared. Other calls into a game from `src/main.rs` count like any shared file's. No
shared file is excused: any naming fails.

---

### R-GEN-002 — Elite Force II's rules are its own package

**Requires:** R-GEN-001

**Requirement.** Rules, names and values that only Elite Force II has MUST live in `src/games/ef2/`.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: with another game's data the loop uses an Elite Force II model, sound, weapon or armour rule.

---

### R-GEN-003 — Behaviour is unchanged by the separation

**Requires:** R-GEN-001

**Requirement.** Moving a rule into a game's package MUST NOT change how that game plays, looks or saves.

**Rationale.** It serves F-GEN-1.

**Verification.** It fails when: the gate or a recorded route fails after a move that passed before it.

---

### R-GEN-004 — A restored level is as it was saved

**Requirement.** A level restored from a save MUST be as it was when it was saved, and the save check MUST fail when it isn't.

**Rationale.** It serves F-GEN-2. The check had counted 11 differing levels in every gate without failing it, and compared
only places and thread counts, so real losses in other levels went unseen (issue 14).

Some things start afresh on purpose: an upper-body clip, the blend between two clips, a character's drift, a weapon's
grown spread, and a character's state machine, which starts again from its first state. Held weapons and attached models are
made again on the next step. Nothing is saved during a scene, so a running scene camera is not covered.

The check sees what a save holds, what is drawn and what is solid. A kind of state that no save holds is not noticed by it.

**Verification.** It fails when: something in a level is moved, resized, stopped or lost by a load, or a loss leaves the check passing.

---

### R-GEN-005 — A game is played from the player's own copy

**Requirement.**

- The engine MUST read a game from the `.pk3` archives of the folder that `--data` names, or else of the remembered folder (M-GEN-003), without unpacking them.
- When the data folder holds no archive directly, the engine MUST take those of every folder named `base` up to five levels below it.
- When two archives hold the same file, the one later by name MUST win, and file names MUST match whatever their case.
- The engine MUST choose the game from the format of the data's first map: `FAKK` Alice, `EF2!` Elite Force II, `IBSP` the Quake III family; it MUST refuse any other.
- When a packaged app has no game inside, is opened with no arguments and remembers no folder that exists, it MUST open setup (R-GEN-007), and MUST end with "No game folder was chosen." if setup is left without one.
- `tools/build_bundle.py --game <ef2, alice or q3>` MUST make a signed macOS app: with `--data`, one holding a copy of the data without its saves and a notice that it is for local use only; with `--no-data`, one with no game.
- The repository MUST NOT hold game data, and the engine MUST NOT run or load an original game's program.

**Rationale.** It serves F-GEN-3: the engine brings the program and the player brings the game.

**Verification.** It fails when:

- A game has to be unpacked, or a later archive's file does not replace an earlier one.
- A game's data starts another game's rules, or a built app holds no notice or cannot find its data.

---

### R-GEN-006 — Maps and models are exported

**Requires:** R-GEN-005

**Requirement.**

- When run with `--extract map` or `--extract model`, a name or `all`, and `--out <folder>`, the engine MUST write binary glTF files of the maps, or of the models with their animations, in the folder.
- When run with `--extract files`, the engine MUST write images as PNG and copy sounds and music.
- Every export folder MUST hold `NOTICE.txt` and a `manifest.json` naming each file, its source and the source's SHA-256.
- The engine MUST export at 0.0254 metres a unit unless `--scale` says otherwise, with Z up turned to glTF's Y up.
- An export of `all` MUST report each item that fails and carry on; an export of one named item that fails MUST end in error.
- When F6 is pressed in the shared loop, the engine MUST export the current map and show where it went or why not.

**Rationale.** It serves F-GEN-4: places and characters can be used outside the game, with their origin recorded.

**Verification.** It fails when:

- An exported file doesn't open, is laid on its side, or has no notice or source recorded.

---

### R-GEN-007 — Setup covers every game

**Requires:** R-GEN-005

**Requirement.** One setup for all games, fed by what each game's package declares.

**Rationale.** Setup named only Alice, so a new player of either Elite Force game had no lead at all (F-GEN-5).

**Verification.** Unit tests on what the packages declare and on the folder check; the window is tried by hand.

---

### R-GEN-008 — A background run leaves the screen and the pointer alone

**Requirement.** One place, `src/background.rs`, decides whether a run may touch the pointer, and every hold, hide or
show goes through it.

**Rationale.** A hold disconnects the mouse from its pointer for the whole Mac even when the window is not shown
(F-GEN-6).

**Verification.** Unit tests on the decision and on the source files; the window and a drive are tried by hand.

---

### R-EF-001 — An Elite Force app opens on its maps

**Requires:** R-GEN-001

**Requirement.** With Elite Force's data the app MUST open on a list of its maps and start the one chosen.

**Rationale.** It serves F-EF-1.

As built (#58), the list's first row is "New Game", which starts `borg1`, and every start from the list asks for the skill. The names are
those of `ext_data/sp_buttontext.dat`, paired with the three skills by their order (assumed). The data's fourth, "EASY, FOR CADETS",
is not offered. `--map`, a loaded save and the developer list don't ask.

**Verification.** It fails when: the app opens a map unasked, or shares a folder with another game.

---

### R-GEN-009 — Full screen belongs to the game

**Requires:** R-GEN-008

**Requirement.** The Dock and the menu bar stay away in full screen.

**Rationale.** The user saw the Dock appear in Elite Force II on moving the mouse down.

**As built.** Ordinary full screen leaves the Dock and the menu bar on auto-hide, so a push at their edge brings
them in. While a game holds the pointer they are hidden outright; in a menu, where the pointer is free, they behave as
in any full-screen app. Cmd+Tab works in both.

**Verification.** It fails when either slides in while the player looks around.

---

### R-EF-002 — Every Elite Force map gives the player footing

**Requires:** R-EF-001

**Requirement.** A player who starts a map MUST stand on its floor where play begins: where its opening scripts put them, else at a start the map provides, except on a map whose own cause is written down.

**Rationale.** It serves F-EF-1.

**Verification.** It fails when: `--arena-walk-check` lists, with no cause of its own written down, a map for lack of room at every start, for a player who ends away from where play begins, or for leaving the map.

**As built.** A `func_usable` and a `func_wall` are brushes that are there or not: spawn flag 1 starts one away, and a
use turns it over (read from the game's program without running it).

---

### R-EF-003 — Elite Force's models draw

**Requires:** R-EF-001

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

---

### R-EF-004 — Elite Force's level scripts run

**Requires:** R-EF-001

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

---

### R-EF2-003 — Elite Force II's menus, controls and settings

**Requires:** R-GEN-005

**Requirement.**

- When Elite Force II is started without a map, the game MUST open on its own main menu, and a new game started there MUST open its first level at the chosen skill.
- The game MUST scale the harm the player takes by the skill level's value in the game's gameplay database, and MUST NOT scale a fall.
- Each command on the game's controls screen MUST take a primary key, an alternate key and a controller button, and a key given to one command MUST leave any other.
- The game MUST keep the player's bindings and settings for the next run (M-GEN-002).
- The menus MUST be worked with the mouse, and MUST move between buttons with the arrow keys or the controller.
- When quick save or quick load is pressed, the game MUST save to or load `quick`, and MUST refuse to save during a scene or a puzzle and say so.
- When a level is changed to, the game MUST save to `auto`.
- From the main menu and in a level, the load and save screens MUST list every save, newest first, twelve at a time, scrolling to the rest, and the save screen MUST offer a new one first.
- Two seconds after the player dies or the mission fails, the game MUST show its mission failure screen, whose load of the last save MUST load this run's latest, or else the newest.
- The game MUST add Invert Look and a Debug Dump binding to the Controls screen, and the developer overlay and puzzle settings to Game Options.
- A save MUST be chosen from the list with the keyboard, the mouse or the controller, and the list MUST show which row is current.
- When there are no saves, the load screen MUST say so.
- When the save chosen can't be read or its level isn't in the game, the game MUST say so on the load screen and MUST stay in the menu.
- When Enter or the controller's A is pressed on a menu, the game MUST press the menu's current button, except while a key is being bound.
- One press MUST NOT act on the menu it opens, nor in the level it leads to.
- The load screen's Load button and the save screen's Save button MUST act on the list's current row.
- When Delete is pressed on the load or save screen, the game MUST name the save on the current row and ask before deleting it.
- When the player agrees, the game MUST delete that save with everything that belongs to it, and MUST NOT delete anything else or anything outside the saves folder.
- When a save can't be deleted, the game MUST say so on the list and MUST stay in the menu.

**Rationale.** It serves F-EF2-2. The menus are the game's own files; ArenaVM's additions are few. The video and audio pages are
shown and change nothing. No default bindings come with the game's data, so the defaults are ArenaVM's choice.

**Verification.** It fails when:

- A menu, control or setting of the game does nothing where the controls screen or a clause says it works.
- A save made in a level can't be found and loaded from the main menu.
- A binding or setting is lost on the next run, or a death leaves no way back to the last save.
- A save is deleted without the player agreeing, or something other than the save they chose is.

---

### R-ALICE-001 — Alice runs on her own game code

**Requires:** R-GEN-005

**Requirement.**

- With Alice's data, the engine MUST run Looking Glass's game loop from her package, except to extract.
- When run with `--validate-all`, the engine MUST read every map, build its collision, read every image and material, and end with `PASS`, or fail.
- The player's ledge catching and hanging MUST apply to Alice and to no other game.
- Alice's saves MUST be written in format 12 and MUST be read from formats 1 to 12 (M-ALICE-001).

**Rationale.** It serves F-ALICE-1: Alice stays as Looking Glass made her while the engine grows into other games.

**Verification.** It fails when:

- Alice's data opens in the shared loop, or `--validate-all` passes a map that can't be read.
- Another game's player hangs from a ledge, or a save Looking Glass made no longer loads.

---

### R-EF-005 — Elite Force's player moves as the game sets it

**Requires:** R-EF-001

**Requirement.** The player runs at 250, as the game's own settings say.

**Rationale.** The first test by hand (SRC-5) found the player far too fast: ArenaVM used Quake 3's 320, and flew at 500, or 1,600 with Shift.

**Verification.** It fails when a stock figure stands where the game has its own.

---

### R-EF2-001 — Weak levels are survivable

**Requires:** R-GEN-003

**Requirement.** Each campaign level's recorded route MUST finish in at least four of six plays with a player who can die, or what stops it MUST be written down.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: a route's plays, on six seeds at a fair frame rate, finish fewer than four times and nothing written says what stops it.

---

### R-EF-006 — Elite Force's characters stand where the maps put them

**Requires:** R-EF-003

**Requirement.** The people and creatures a map places are there.

**Rationale.** The user's test needs maps with enemies on them (SRC-5). The maps place more than 60 kinds of characters, and the game's data describes them. The lists say nothing of health: it is the map's, or belongs to the class.

**Verification.** It fails when a placed character is missing or broken.

---

### R-EF2-002 — Remaining Elite Force II gaps are closed

**Requires:** R-GEN-003

**Requirement.** `max_inactive_time`, puzzle `key` and `newline`, and m8l2a's `putawayweapon`, `disableuseweapon` and `turntowardsentity` MUST do what the original does, or be listed as known gaps with the reason.

**Rationale.** It serves F-EF2-1.

**Verification.** It fails when: one of them is neither done nor listed.

---

### R-EF2-004 — A round player is held by a curve only where they touch it

**Requirement.** A round player walks past a pipe or other curve as closely as their body allows, and slides along it.

**Rationale.** Hulls carry extra planes made for a box. Moved out by a round body's 22 units, those planes meet up to 31
units from a square corner, so a player was stopped by nothing in reach. Where a curve's facets join, two such planes
left no direction to slide in: beside the pipe at the way out of m1l1c's tunnel the player stood still for good
(issue #37). The rounding is only as seen from above; the tops of steps and ledges are met as before.
Brushes keep their planes: with those rounded too, most drops through m7l2b's broken floor ended on a ledge halfway
down, where the level lets the player fall to the bottom.

**Verification.** Unit tests hold the pipe that caught the player, a curve's corner beside a brush's, and a curve's edge; the
walk checks and recorded routes show that nothing else moved.

---

### R-EF2-005 — A death thread named too late still runs, once

**Requires:** R-GEN-003

**Requirement.** A character killed before the script has named their death thread still has it run, once.

**Rationale.** Scripts spawn a character and name the thread a moment later: m6-deck8's waits 0.05 s. A shot that lands
in between kills someone with no thread, and a script that counts deaths then waits for good (issue #38). How the
original game treats this is not known, so the behaviour is assumed. Keeping a new arrival from harm would also close
the gap, but nothing known of the original supports it.

**Verification.** Unit tests kill a character before and after the thread is named, and save and load one still owed a
thread. The test player of the recorded routes holds fire for 0.3 s when somebody appears, so no route reaches the case.

---

### R-EF2-006 — A character the player kept off its place goes there once they move

**Requires:** R-GEN-003

**Requirement.** A character the player keeps from its place finishes the walk when the player has moved off.

**Rationale.** A character's walk stops 40 units from the player, and one whose goal is where the player stands has
arrived. For a node that left the character short of it for good. In m6-deck8 Tuvok is sent to a panel beside a door.
With the player waiting there he stopped 16 to 24 units short, before the door's opening; he can't be pushed, and what was
left of the opening is narrower than the player (issue #39). How the original settles this isn't known, so the behaviour
is assumed; a walk to a node there is a walk to the node.

**Verification.** Unit tests keep a character off a node and then move the player. The recorded route of m6-deck8 passes
the door with the player where they kept Tuvok off his panel.

---

### R-EF2-007 — The player's display shows the radar and marks what the player looks at

**Requires:** R-GEN-003

**Requirement.** The Tactical Eye Display has its radar and its identification overlay, as the training levels describe them.

**Rationale.** The second and third training levels tell the player to look for them, and neither was drawn (issue #47). What
shows, in which colour and with which words comes from the game's database; the distances and times from static reading of
the original program.

**Verification.** Unit tests hold where blips fall and who gets a frame; captures of the two training levels show both.

---

### R-EF2-008 — The game's own screens tell what has happened

**Requires:** R-GEN-003

**Requirement.** The game tells the player on its own screens what was taken, that there are new objectives and who is speaking,
and its options screen changes the radar's view.

**Rationale.** The game has these screens and ArenaVM drew none of them (issue #60). Which screen shows what, and for how long,
comes from the game's files and static reading of the original program; MENUS.md says which screens are not shown and why.

**Verification.** Unit tests hold the timing, the settings and the words; captures of the levels show the screens.

---

### R-EF-007 — Elite Force's player is equipped

**Requires:** R-EF-003, R-EF-005

**Requirement.** The player has the game's weapons and can restock.

**Rationale.** The user's test needs equipment for the player (SRC-5). `weapons.dat` and `items.dat` describe it.

**Verification.** It fails when a weapon can't be fired or restocked.

The times and distances of the seeking shot, and how fast and how far the scope closes, are read from the
game's program. That the seeking shot's sideways step is taken level is assumed.

---

### R-EF2-009 — A climber isn't held by a curved wall

**Requires:** R-GEN-003

**Requirement.** Whoever looks down a ladder and pushes gets down it, and up it likewise.

**Rationale.** The movement keeps a list of the faces a move has met, and leaves out one that repeats a face already on
it. Two neighbouring faces of a curve can agree to within half a degree: the second was taken for a repeat, though the
move still went into it, and the body stopped. As the next move began at the same place with the same push, it stopped
for good. The ladder down in `ent-training1` held about one player in six this way (issue #85), depending on where within a
unit or so they took hold.

**Example.** On that ladder a player pushing straight at the wall used to be able to hang at some thirty places; pushing another
way freed them.

**Verification.** A unit test climbs down a curved wall from many heights at several frame rates; the stretch of the
training level is played over and over; the recorded routes with ladders and Alice's checks still pass.

---

### R-EF-008 — Elite Force's enemies fight

**Requires:** R-EF-006, R-EF-007

**Requirement.** Enemies see, move, fight and die.

**Rationale.** This makes the maps worth testing by hand (SRC-5). The campaign's maps hold about 9,000 waypoints and combat points to move by; the combat points are places to shoot from and to take cover (#80).

**Verification.** It fails when an enemy in plain sight does nothing.

**As built.** A spawner that has brought its last character sets off its `target`, and that character's death sets off
the spawner's `closetarget` in place of its own target (read from the game's program without running it).

---

### R-EF2-010 — A character sent somewhere stops there

**Requires:** R-EF2-002

**Requirement.** A character who is sent somewhere stands there when it arrives, as the level's maker placed it.

**Rationale.** A walk used to be over as soon as the character was within one frame's step of its goal, where it then stood. At a
run and a slow frame that is 10 units and more. In `m6-deck8_redalert` Tuvok runs to a node beside a hatch and opens it, and
the script makes him impossible to push. More than 8 units short, he and the open leaf left less room than the player's 44
units, and the way on was closed for good (issue #92).

**Example.** Tuvok's node is at x -13544. In a game saved with him at -13532.8 the player could not pass in 14 plays of 14; with him at
-13541.9 always.

**Verification.** Unit tests walk a character to a place at four frame rates and load an old save; the red alert level is played
from both saved games and over its whole route.

---

### R-EF2-011 — What breaks apart bursts where it is seen

**Requires:** R-EF2-002

**Requirement.** A wall or door that is blown apart bursts where the player sees it.

**Rationale.** A brush's bounds are given in the level's own coordinates. The engine took them as measured from the brush's origin and
added the origin again, so the burst played at about twice the distance from the level's zero point, often outside the level (issue
#95). All 127 breakable brushes of the game's maps have an origin.

**Example.** A brush with its middle at (1032, 0, 48) and its origin at (1000, 0, 0) burst at (2032, 0, 48).

**Verification.** A unit test breaks a brush with an origin where the map has it and again after it moved.

**Pieces.** A map's breaking brush can list piece models in `debrismodel`; the flags add metal or rock pieces, `amount` says how
many of each and `severity` how hard they are thrown. Nothing was thrown before (issue #102). How long a piece lies, how fast it
falls and how it bounces are **assumed**.

---

### R-EF-009 — Elite Force's campaign is played through

**Requires:** R-EF-004, R-EF-008

**Requirement.** The campaign runs from its first level to its last.

**Rationale.** The user would like the campaign enabled (SRC-5). It is built level by level, first the opening mission, then the rest in order.

**Verification.** It fails when a level can't be finished.

C7 to C9 were found missing by playing the first levels, and are written as built. That a squad member
stops following when told to do something else, and the health of a brush that names none (10), are assumed.

**As built, from voy1 on (#98).** A ladder is climbed only while the middle of the body is in it (C7), so one can
crawl off its side. A `ref_tag` with a target faces it, which is how most cameras of the scenes are aimed. A character sent
to a place at once waits while someone stands there. Read from the game's program without running it, except that a companion
steps out of the player's way, and how, which is assumed.

---

### R-EF-010 — Elite Force's turrets aim and fire

**Requires:** R-EF-003, R-EF-008

**Requirement.** Elite Force's turrets guard what the maps put them to guard.

**Rationale.** Six of the campaign's maps have them (#66, left from #50).

**Verification.** It fails when: a turret stands idle before the player; a switched off or broken one fires; its shots
pass through the player or the walls; it can't be broken; a character stands by while it fires on them; or it
turns silently or fires with still barrels.

**As built.** A turret turns at its map's speed, 30 degrees a second without one, its arm no further than 60 degrees to
either side of where the map turns its base and its head no further than 90 up or down. It reaches 512 units unless the
map says otherwise. It waits a second before its first shot, and returns to rest five seconds after losing its enemy.
The two makes differ: the Dreadnought's fires two barrels in turn, the Forge's one shot with a small burst. They were
read from the game's program without running it. Assumed: that a turret aims only at the player and characters, how much
a Forge shot harms (3), where the muzzle is, and that harm to the base counts as harm to the head.

Characters against a turret that is on see and fight it as they do anyone else; one that is switched off is let be
(assumed). A turret sounds as it starts and stops turning and, holding an enemy it has no shot at, once a second. The
Dreadnought's head has barrels that move, in turn, played once for each round; the Forge's has none.

## Architecture

#### A-GEN-001 — Entry point, game profiles and rules

The boundary between the games. A game is a folder of `src/games/` that declares a `Profile`; shared code asks the active
one and names no game. A world holds its own pointer to the
rules, so tests can run the shared loop with a game that declares nothing. Before anything is activated, `active` gives
Alice's profile. Built description: the implementation site's Architecture and Game profiles pages.

| | Statement |
|---|---|
| P1 | provides: start-up (`src/main.rs`), which sets the working folder and hands the run to Alice's code or to the<br>shared loop, after the active game's set-up commands; the configured data folder and private settings files<br>(`src/setup.rs`) |
| P2 | provides: `games::detect`, which names a game's profile from its data, and `games::activate` and `games::active`,<br>which hold the running game's (`src/games/mod.rs`) |
| P3 | provides: `Profile`, a game's measurements (speeds, body, eye, steps, falls), and `Rules`, the names, values and<br>functions a game adds; each rule left out by a game that doesn't do it |
| U1 | uses A-GEN-002 — the data a profile is detected from |
| K1 | Shared code MUST take a game's differences from the active profile and its rules (R-GEN-001). |
| K2 | One run of the program MUST activate at most one profile. |

---

#### A-GEN-002 — Game data and format readers

Everything a game shows or plays comes from the player's own archives through this one view of them. Formats are read
by the engine's own parsers. See the implementation site's assets, BSP and models pages.

| | Statement |
|---|---|
| P1 | provides: `Assets`, the files of the `.pk3` archives of a data folder by case-insensitive name (`src/assets.rs`) |
| P2 | provides: readers of the map formats (`src/bsp.rs`), materials and images (`src/materials.rs`, `src/texture.rs`,<br>`src/dds.rs`), skeletal and vertex models (`src/skeletal.rs`, `src/tan.rs`, `src/arena/models.rs`) and video<br>(`src/movie.rs`) |
| K1 | The engine MUST read game data through `Assets` and MUST NOT run an original game's program or scripts natively. |

---

#### A-GEN-003 — Rendering

One renderer serves both game paths. The renderer names no game: each one declares its differences in `Rules::drawing`.
See the implementation site's rendering page.

| | Statement |
|---|---|
| P1 | provides: `Scene`, a map's surfaces batched by material with animated layers and door models (`src/render.rs`,<br>`src/render/`) |
| P2 | provides: skies, portal cameras, water, visibility, lighting, particles and effects (`src/sky.rs`, `src/water.rs`,<br>`src/visibility.rs`, `src/lighting.rs`, `src/particles.rs`, `src/render_fx.rs`) |
| P3 | provides: `Drawing`, what a game declares it does differently when its world is drawn (`src/render/drawing.rs`,<br>`Rules::drawing`) |
| U1 | uses A-GEN-002 — maps, materials, images and emitters |
| U2 | uses A-GEN-001 — what differs between games |
| K1 | The renderer MUST draw through miniquad and macroquad, kept in `vendor/`, with no other rendering library. |

---

#### A-GEN-004 — Collision and movement

The same collision answers the player, characters and shots. Where a game's solids behave differently, such as Alice's
curved patches that stop a body from both sides, the game declares it and the code reads it once, when a world is built. What each stops is described on the implementation site's
collision and movement page.

| | Statement |
|---|---|
| P1 | provides: swept box and round-body collision against a map's brushes, patches and moving shapes<br>(`src/collision.rs`, `src/collision/`) |
| P2 | provides: the player's fixed-step movement, ledge catches, ladders, ropes and liquids (`src/movement.rs`,<br>`src/ledge.rs`, `src/traversal.rs`) |
| P3 | provides: the doors and brush movers a map itself defines (`src/arena/movers.rs`) |
| P4 | provides: `collision::Rules`, what a game declares its solids do differently (`src/collision.rs`, `Rules::collision`) |
| U1 | uses A-GEN-002 — the map's geometry |
| U2 | uses A-GEN-001 — the body and movement of the active profile |
| K1 | A change to collision, doors or Use MUST be checked by replaying the recorded routes in `scripts/drives/`. |

---

#### A-GEN-005 — Audio

Audio is shared and names no game: a game declares what differs as `Rules::sounds`. See the implementation site's
audio page.

| | Statement |
|---|---|
| P1 | provides: playback of sounds, music, speech and loops from the game's archives, placed in the world<br>(`src/audio.rs`, `src/audio/`) |
| P2 | provides: the sounds named on animation clips' timelines (`src/animation_events.rs`) |
| P3 | provides: obstruction and early reflections computed from the map |
| U1 | uses A-GEN-002 — sound files and definitions |
| U2 | uses A-GEN-004 — what stands between a sound and the listener |
| K1 | A run with `--no-audio` MUST play nothing. |

---

#### A-GEN-006 — Shared game loop of the Quake III family

Elite Force II is played by this loop, and Elite Force and other Quake III-family maps are walked in it. The headless
checks (`--arena-check`, `--arena-save-check`, `--arena-visit-check` and the rest) use the script world without this
loop's window: only drive routes and captured frames run `viewer::run` itself. See the implementation site's game loop
and interface pages.

| | Statement |
|---|---|
| P1 | provides: the path for every game that isn't Alice: its commands and headless checks (`src/arena/mod.rs`) and the<br>game loop `viewer::run` (`src/arena/viewer.rs`, with the steps of a frame in `src/arena/viewer/`) |
| P2 | provides: the game's own menu and HUD files (`src/arena/ui.rs`, `src/arena/ui_model.rs`), key and controller<br>bindings (`src/arena/bindings.rs`) |
| P3 | provides: drive routes that play a level through the real loop (`src/arena/drive.rs`) and crash reports<br>(`src/arena/crash.rs`) |
| P4 | provides: frame pacing, the window, controllers and the app bundle's folders (`src/platform/`) |
| U1 | uses A-GEN-007 — the level's entities and scripts |
| U2 | uses A-GEN-003 — drawing |
| U3 | uses A-GEN-004 — movement and collision |
| U4 | uses A-GEN-005 — sound |
| U5 | uses A-GEN-001 — the active game |
| K1 | The loop MUST NOT name a level or a character. |

---

#### A-GEN-007 — Script world and characters

This runs a game's own data rather than code written per level. See the implementation site's level scripts, actors
and arsenal pages; what each level does is in `docs/games/ef2/levels/` of the code branch.

| | Statement |
|---|---|
| P1 | provides: the level script compiler and its cooperative virtual machine (`src/arena/script/lang.rs`, `vm.rs`) |
| P2 | provides: the `World` of entities, triggers, motion, cameras and dialogue that scripts act on, and the commands on<br>it (`src/arena/script/`) |
| P3 | provides: characters and animated props, their state machines, navigation and cinematics (`src/arena/actors/`) |
| P4 | provides: the player's weapons and items, and the gameplay database (`src/arena/script/arsenal.rs`,<br>`src/arena/gameplay.rs`) |
| P5 | provides: the state of play as data, for saves (`src/arena/script/savestate.rs`) |
| U1 | uses A-GEN-002 — scripts, definitions and state machines |
| U2 | uses A-GEN-004 — sight, footing and what stops a shot |
| U3 | uses A-GEN-001 — the rules of the active game |
| K1 | A command the engine doesn't know MUST be counted and the script carried on. |
| K2 | State that play changes and a level's data can't rebuild SHOULD be held by the save and compared by the save check<br>(R-GEN-004). |

---

#### A-GEN-008 — Extractor

See the implementation site's extractor page and R-GEN-006.

| | Statement |
|---|---|
| P1 | provides: export of maps and models as binary glTF, and of images, sounds and music as files<br>(`src/arena/extract.rs`, `src/arena/gltf.rs`) |
| P2 | provides: a Blender add-on that applies a map's lightmaps (`tools/blender/`) |
| U1 | uses A-GEN-002 — the same readers the engine draws from |
| U2 | uses A-GEN-007 — where a map's entities stand |
| K1 | The extractor MUST need no dependency beyond those of the engine. |

---

#### A-GEN-009 — Packaging and check tools

The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. A
default that is not there means the player does not have that game, so its checks are skipped; a named one that is not
there is a mistake. A relative name is taken from the folder the gate is started in. The engine enters its home folder
before it opens the data, so it is given full paths. `tools/test_check.py` checks all of this without game data.

Elite Force's checks are its maps check and its walk check, which fails when fewer than 92 of the 104 maps give the
player footing. The app builder makes an app for `ef2`, `ef`, `alice` or `q3`.

The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py`, `tools/test_check.py` and
`tools/test_build_bundle.py`; the other Python tests in `tools/` are not part of it. `package_windows.py` and the Windows setup are
inherited from Looking Glass.

Alice's checks are listed in `tools/alice_checks.py`: a quick headless set in the everyday gate, the slow and windowed
ones in the `alice` stage, and the ones known to fail, which are not run but counted. `tools/alice_hashes.py` records
and compares the `HASH` lines of `--registry-check`; a baseline comes from game data and stays out of the repository.

| | Statement |
|---|---|
| P1 | provides: the project's gate, `scripts/check.sh`: unit tests, the boundary and name checks and, where each game's data<br>is found, its game checks; `scripts/check.sh alice`: every Alice check not listed as known to fail |
| P2 | provides: the boundary check, which fails on any shared file naming a game (`tools/check_boundaries.py`), and the name check, which fails on any name of one game's data in shared code and<br>compares only where all three games' data is found (`tools/check_names.py`) |
| P3 | provides: the macOS app builder (`tools/build_bundle.py`) |
| P4 | provides: the audit of what may be committed and the source packager (`tools/check_source.py`,<br>`tools/package_source.py`) |
| K1 | The gate MUST run, for every game whose data folder is present, that game's everyday checks, say which games it<br>skipped and, where it leaves checks of a game to a named stage or does not run them, say how many and the stage. |
| K2 | The gate's game checks MUST each run with a home folder of their own under `target/check/`. |
| K3 | The gate MUST fail before it builds or checks anything when a variable names a data folder that is not there, and<br>name the variable and the folder. |
| K4 | The gate MUST give the engine each data folder as a full path. |

---

#### A-EF2-001 — Elite Force II package

Only what Elite Force II's data doesn't say is here. Its drive routes are in `scripts/drives/ef2/` and its notes in
`docs/games/ef2/`.

| | Statement |
|---|---|
| P1 | provides: Elite Force II's profile and rules: measurements, door, stand-in, blood, dissolving, fonts and menu<br>values (`src/games/ef2/mod.rs`) |
| P2 | provides: its default keys and controller buttons (`src/games/ef2/controls.rs`) |
| P3 | provides: ArenaVM's additions to its menus (`src/games/ef2/menus.rs`) |
| P4 | provides: the Borg's adaptive armour and guards (`src/games/ef2/adapt.rs`) |
| P5 | provides: the names of its data files, screens, entity classes, animations and night-vision mode, which shared<br>code reads from the rules (`src/games/ef2/names.rs`) |
| U1 | uses A-GEN-001 — the profile it declares |
| U2 | uses A-GEN-007 — the world its rules act on |
| K1 | A rule, name or value only Elite Force II has MUST be declared here (R-GEN-002). |

---

#### A-EF-001 — Elite Force package

The game of 2000, slug `ef`; its saves and settings are in that folder. The keys are the ones its own `default.cfg` binds, for
the commands ArenaVM acts on in a map; that the single-player game starts with that file is assumed, and so are the
controller's buttons. The measurements are the figures ArenaVM uses for any Quake 3 game, because the data doesn't
state them; nothing has been compared with the original. Its models (R-EF-003) and level scripts (R-EF-004) are not
read yet. Its notes are in `docs/games/ef/`.

| | Statement |
|---|---|
| P1 | provides: Elite Force's profile: its measurements, all assumed, and rules that declare its keys and nothing else<br>(`src/games/ef1/mod.rs`) |
| P2 | provides: its default keys and controller buttons (`src/games/ef1/controls.rs`) |
| P3 | provides: `is_data`, which tells its data from other `IBSP` data by the compiled level scripts it holds<br>(`src/games/ef1/mod.rs`) |
| U1 | uses A-GEN-001 — the profile it declares, and the detection that asks it |
| K1 | A rule, name or value only Elite Force has MUST be declared here (R-GEN-001). |
| K2 | Its profile MUST NOT take a rule, name or value from another game's package (R-EF-001). |

---

#### A-ALICE-001 — Alice's package

Alice's gameplay is the Looking Glass contributors' work, moved into one package. No shared file names it; `src/main.rs`
calls its `run`. Her level notes are in `docs/games/alice/`.

| | Statement |
|---|---|
| P1 | provides: Looking Glass's game: its own loop, levels, characters, weapons, menus, saves, data setup and checks<br>(`src/games/alice/`) |
| P2 | provides: her profile, which declares that the game plays in code of its own |
| U1 | uses A-GEN-002 — her data |
| U2 | uses A-GEN-003 — drawing |
| U3 | uses A-GEN-004 — movement and collision |
| U4 | uses A-GEN-005 — sound |
| U5 | uses A-GEN-001 — the profile it declares |
| K1 | A change for another game MUST NOT change how Alice plays. |

## Stored data

#### M-GEN-001 — Saved game of the shared loop

JSON, written by `src/arena/script/savestate.rs`. `<home>` is `ARENAVM_HOME`, else
`~/Library/Application Support/ArenaVM`; `<game>` is the profile's short name. The structure in code (`Save`,
`EntState`, `ActorState`) is the field list; the clauses group it.

| | Statement |
|---|---|
| F1 | name: text · key — `quick`, `auto`, or `save001` upwards; the file is `<home>/saves/<game>/<name>.json` |
| F2 | version: integer — 1; a file of another version is refused |
| F3 | map: text — the level the save is of |
| F4 | player: position, view angles, health, armour, weapons, ammunition and clips |
| F5 | entities: list — each entity's place, size, look, solidity, motion, timers, threads and, for a character, its state |
| F6 | scripts: the running threads and the level and game variables |
| F7 | kept: map name to saved game — the levels left earlier and kept to come back to, written as `joined` |
| F8 | effects: objectives, collectibles, screens, lights, weather, fog, camera and other state the scripts set |
| I1 | A save MUST hold no game content beyond names and state; the level's data rebuilds the rest. |
| I2 | A save MUST be written to a temporary file and renamed into place. |
| I3 | A field added later MUST have a default, so that an older save still loads (R-GEN-004). |

---

#### M-GEN-002 — Settings and key bindings

A setting never changed takes its default: `m_invert_pitch` 0, `sensitivity` 5, `cl_run` 1, `cg_crosshair` 1,
`m_filter` 0, `arenavm_overlay` 1, `arenavm_puzzles` 1, `skill` 1. A setting is written as soon as it changes. The
collectibles already counted are kept here too, as `arenavm_secretstaken`. A command the file doesn't mention takes
the game's default, which gives up any key the file has given another command. `<home>` is as for M-GEN-001.

| | Statement |
|---|---|
| F1 | setting name: text · key — a game's `cvar` name, lower case |
| F2 | setting value: text |
| F3 | command: text · key — one of the game's commands, such as `+forward` |
| F4 | primary: text · optional — a key or mouse button |
| F5 | alternate: text · optional — a second key |
| F6 | controller: text · optional — a controller button |
| I1 | Settings MUST be kept as tab-separated `name value` lines in `<home>/<game>/settings.cfg`. |
| I2 | Bindings MUST be kept as tab-separated `command primary alternate controller` lines in<br>`<home>/<game>/bindings.cfg`. |
| I3 | A key MUST belong to one command at a time among keys, and a controller button among buttons. |

---

#### M-GEN-003 — Remembered data folder

Where the player's copy of a game is. Run from a terminal, the working folder is the current one unless `ARENAVM_HOME`
or `LOOKING_GLASS_HOME` names another. The file is replaced by writing beside it and renaming.

| | Statement |
|---|---|
| F1 | data folder: path · key — one line of `private/data-path.txt` in the working folder |
| I1 | A packaged app's working folder MUST be `ARENAVM_HOME` if set, else<br>`~/Library/Application Support/ArenaVM/<game>`. |
| I2 | An app with a game inside MUST record the data inside it at each launch. |
| I3 | `--data` MUST take precedence over the remembered folder. |

---

#### M-ALICE-001 — Alice's saves and preferences

Looking Glass's own formats, unchanged. The save folder is `private/saves` in the working folder, or `--save-dir`.
`preferences.json` is in `private/`, or `LOOKING_GLASS_SETTINGS_DIR`. See `docs/games/alice/SAVES.md`.

| | Statement |
|---|---|
| F1 | slot: quick, auto, one, two or three · key — `<save folder>/<slot>.json`, with `<slot>.previous.json` behind it |
| F2 | format: integer — 12 is written; 1 to 12 are read |
| F3 | game data fingerprint: text — the data the save was made with |
| F4 | campaign: player statistics and the levels visited |
| F5 | preferences: resolution, display, mouse, camera, run, subtitles, bindings and controller settings, in<br>`preferences.json` |
| I1 | A save file MUST NOT exceed 8 MiB, an array 10,000 elements or the cached visits 72. |

## Revision history

| Version | Date | Change |
|---|---|---|
| 0.11.24 | 2026-12-30 | as built (#113): scripts end with their character, faces, bearing, width, frames, teleporters, beams and hidden guns; #115 settled |
| 0.11.23 | 2026-12-30 | as built (#111): a trigger goes off for whom its flags, side and name say, player or character |
| 0.11.22 | 2026-12-29 | Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98) |
| 0.11.21 | 2026-12-29 | as built (#107): a trigger's character isn't its own name, and a save keeps whom names mean and who waits unseen |
| 0.11.20 | 2026-12-29 | as built (#102): a breaking brush throws the pieces its map lists |
| 0.11.19 | 2026-12-29 | The menu offers video, sound and credits pages; a shown setting takes effect at once and holds (#103) |
| 0.11.18 | 2026-12-29 | as built (#105): the player's line to a usable character, the transporter's glow, scripts' events, the eye's beam and the crouched height |
| 0.11.17 | 2026-12-29 | as built (#104): scripts wait until an animation they asked for has ended |
| 0.11.16 | 2026-12-29 | as built (#80): characters use the map's combat points, spread round the enemy, follow a leader and leave out of sight |
| 0.11.15 | 2026-12-29 | The skill page offers four choices, the cadet's first (#78) |
| 0.11.14 | 2026-12-29 | what scripts ask of characters: look and view, crouch and move, beam in, unseen wait, use key (#69) |
| 0.11.13 | 2026-12-29 | TC-5 verifies that the first Elite Force's own menu starts the campaign, saves, loads and leaves (#97) |
| 0.11.12 | 2026-12-29 | as built (#81): fights follow the skill the player chose (C7, V2); the infinity modulator is excepted from the Borg's adapting (C6) |
| 0.11.10 | 2026-12-29 | New R-EF2-010: A character sent somewhere stops there |
| 0.11.9 | 2026-12-29 | #90, #91: breakable brushes break and throw pieces (C9), a turret's shot drawn from the data's images (C10); #87: the crew fight turrets (C6); turrets are heard turning and their barrels move (C7) |
| 0.11.8 | 2026-12-29 | Ladders, followers and what breaks, found by playing the first levels |
| 0.11.7 | 2026-12-29 | as built (#93): stasis doors, platforms, trains, timers and bobbing, turning and swinging brushes go by their keys |
| 0.11.6 | 2026-12-29 | as built (#94): the start film eflogo plays once at a player's start before the list of maps (not for --map, a save or a counted run unless ARENAVM_FILMS=1); New Game plays no film; intro.bik is the scripts' (#70); film fades are kept over a level change and in a save |
| 0.11.5 | 2026-12-29 | as built (#70): a script's films are shown, with their fades, and skipped |
| 0.11.4 | 2026-12-29 | characters stand on a door, lift or script's mover as the player does, and one it can't take is not put into the world (#88) |
| 0.11.3 | 2026-12-29 | New: a climber isn't held by a curved wall (#85) |
| 0.11.2 | 2026-12-29 | what breaks explodes and throws pieces (#67) |
| 0.11.1 | 2026-12-29 | as built (#86): an Elite Force door or lift goes by its model's bounds a unit wider each way, not its solid brushes, the other way if the lip is longer, and takes the player on it with it |
| 0.11.0 | 2026-12-29 | as built (#66): turrets aim and fire as R-EF-010 says |
| 0.10.21 | 2026-12-29 | as built (#84): a scene shown by a script's camera can be skipped; it is run fast and unheard until the camera is given back |
| 0.10.20 | 2026-12-29 | as built (#76, #77): Elite Force's doors turn by script, wait their delay and fire their targets, and a trigger fires its target2; a door turned by a script is no longer skipped (#76) |
| 0.10.19 | 2026-12-29 | as built (#54): the photon burst's second shot seeks, the scope zooms as the game's does, stations that run out show their used-up model, and level scripts set armour and the weapon held |
| 0.10.18 | 2026-12-29 | as built (#44): what enemies come by and attack with, ten hits until the Borg adapt, the drives by name; characters hold their weapons; cover is #80 |
| 0.10.17 | 2026-12-29 | as built (#71): Elite Force's doors open on approach, with this game's speed, wait, flags and harm |
| 0.10.16 | 2026-12-29 | as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there |
| 0.10.15 | 2026-12-29 | New R-EF2-008: The game's own screens tell what has happened |
| 0.10.14 | 2026-12-29 | as built (#59): tools/build_macos.py is removed; build_bundle.py makes the apps |
| 0.10.13 | 2026-12-29 | as built (#57): objectives, mission text, music, delayed script and slowed time follow the scripts |
| 0.10.12 | 2026-12-29 | As built (#55): doors, sounds, triggers and usable brushes do what the maps' keys say |
| 0.10.11 | 2026-12-29 | Characters' health is the map's or their class's, not the lists'; the test cases name the census and what the unit tests do (#42) |
| 0.10.10 | 2026-12-29 | as built (#50): placed models are solid, break and are used, and turrets and cargo barrels are drawn |
| 0.10.9 | 2026-12-29 | As built (#56): cameras go along tracks, keep their distance and fly recorded flights; a scene can be saved |
| 0.10.8 | 2026-12-28 | as built (#43): consoles give a little at a time, saves keep what was taken, an empty weapon gives way; as built (#43): four files the tables name are missing from the data |
| 0.10.7 | 2026-12-28 | New R-EF2-007: The player's display shows the radar and marks what the player looks at |
| 0.10.6 | 2026-12-28 | Placed models as built: skins, first frame, or going round their frames where the map marks them (#8) |
| 0.10.5 | 2026-12-28 | As built (#9): scripts run before there are characters or models, are never held up by a character, and go on after a load |
| 0.10.4 | 2026-12-28 | as built (#48): every Elite Force map gives footing; usable brushes are solid while there, and origin-brush models stand where they are drawn |
| 0.10.3 | 2026-12-28 | as built (#30): one set-up window for every game |
| 0.10.2 | 2026-12-28 | as built (#40): TC-1 names its two tests; full screen hides the Dock and menu bar while the pointer is held |
| 0.10.1 | 2026-12-28 | as built (#7): a map opened from the list starts where play begins, passing over a start with no room or someone in it; borg5, dn2 and dn8 fail, their platforms not yet solid where they stand |
| 0.10.0 | 2026-12-28 | New R-EF-005: Elite Force's player moves as the game sets it |
| 0.9.0 | 2026-12-28 | New R-EF2-006: A character the player kept off its place goes there once they move |
| 0.8.0 | 2026-12-28 | New R-EF2-005: A death thread named too late still runs, once |
| 0.7.0 | 2026-12-28 | New R-EF2-004: A round player is held by a curve only where they touch it |
| 0.6.0 | 2026-12-28 | as built (#6): Elite Force's own package; its walk check and the app builder's test run in the gate; New A-EF-001: Elite Force package |
| 0.5.0 | 2026-12-28 | New R-GEN-008: A background run leaves the screen and the pointer alone |
| 0.4.10 | 2026-12-28 | as built (#33): Enter presses the current button on every menu; the save screens' own Load, Save and Delete buttons act on the current row, and deleting asks first |
| 0.4.9 | 2026-12-28 | as built (#35): the package declares Elite Force II's data file, screen, entity class and animation names |
| 0.4.8 | 2026-12-28 | As built (#34): the gate also checks shared code for names of one game's data |
| 0.4.7 | 2026-12-28 | as built (#19): one list of saves for the main menu and a level, worked by keyboard too, scrolling, and saying when it is empty or a save can't be read |
| 0.4.6 | 2026-12-28 | as built (#18): the game loop's steps are in src/arena/viewer/ |
| 0.4.5 | 2026-12-28 | as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired |
| 0.4.4 | 2026-12-28 | as built (#31): a game declares what its solids do differently (collision::Rules) |
| 0.4.3 | 2026-12-28 | as built (#3): each game declares how its world is drawn; the renderer names no game |
| 0.4.2 | 2026-12-28 | as built (#2): start-up takes set-up commands from the active game; the data folder and settings writes are shared in src/setup.rs; as built (#2): the mixer names no game |
| 0.4.1 | 2026-12-28 | as built (#20): Alice's everyday checks run in the gate, the slow and windowed ones in its alice stage, known failures are counted |
| 0.3.3 | 2026-12-28 | as built (#29): a named data folder that is missing fails the gate, and the engine gets full paths |
| 0.3.2 | 2026-12-28 | Specification audit (#15): test case names the tests and checks that exist; Specification audit (#15): acceptance brought in line with the feature's criteria; New R-GEN-006: Maps and models are exported; New R-ALICE-001: Alice runs on her own game code; New A-GEN-008: Extractor; New A-GEN-007: Script world and characters; New A-GEN-002: Game data and format readers; New M-GEN-002: Settings and key bindings; New M-GEN-003: Remembered data folder; New M-GEN-001: Saved game of the shared loop; New M-ALICE-001: Alice's saves and preferences |
| 0.3.1 | 2026-12-28 | as built (#14): C4 names the levels the check can run |
| 0.2.1 | 2026-12-28 | as built (#1): the entry point exception is src/main.rs calling a game's run; C4, the listed counts may only shrink |
| 0.1.0 | 2026-01-01 | Initialized |
| 0.11.23 | 2026-12-30 | as built (#111): a trigger goes off for whom its flags, side and name say, player or character |
| 0.11.22 | 2026-12-29 | Elite Force's first mission away from the ship plays from voy1 to its return: teleporters, fixits, fliers, stations, stepping in the air (#98) |
| 0.11.21 | 2026-12-29 | as built (#107): a trigger's character isn't its own name, and a save keeps whom names mean and who waits unseen |
| 0.11.20 | 2026-12-29 | as built (#102): a breaking brush throws the pieces its map lists |
| 0.11.19 | 2026-12-29 | The menu offers video, sound and credits pages; a shown setting takes effect at once and holds (#103) |
| 0.11.18 | 2026-12-29 | as built (#105): the player's line to a usable character, the transporter's glow, scripts' events, the eye's beam and the crouched height |
| 0.11.17 | 2026-12-29 | as built (#104): scripts wait until an animation they asked for has ended |
| 0.11.16 | 2026-12-29 | as built (#80): characters use the map's combat points, spread round the enemy, follow a leader and leave out of sight |
| 0.11.15 | 2026-12-29 | The skill page offers four choices, the cadet's first (#78) |
| 0.11.14 | 2026-12-29 | what scripts ask of characters: look and view, crouch and move, beam in, unseen wait, use key (#69) |
| 0.11.13 | 2026-12-29 | TC-5 verifies that the first Elite Force's own menu starts the campaign, saves, loads and leaves (#97) |
| 0.11.12 | 2026-12-29 | as built (#81): fights follow the skill the player chose (C7, V2); the infinity modulator is excepted from the Borg's adapting (C6) |
| 0.11.10 | 2026-12-29 | New R-EF2-010: A character sent somewhere stops there |
| 0.11.9 | 2026-12-29 | #90, #91: breakable brushes break and throw pieces (C9), a turret's shot drawn from the data's images (C10); #87: the crew fight turrets (C6); turrets are heard turning and their barrels move (C7) |
| 0.11.8 | 2026-12-29 | Ladders, followers and what breaks, found by playing the first levels |
| 0.11.7 | 2026-12-29 | as built (#93): stasis doors, platforms, trains, timers and bobbing, turning and swinging brushes go by their keys |
| 0.11.6 | 2026-12-29 | as built (#94): the start film eflogo plays once at a player's start before the list of maps (not for --map, a save or a counted run unless ARENAVM_FILMS=1); New Game plays no film; intro.bik is the scripts' (#70); film fades are kept over a level change and in a save |
| 0.11.5 | 2026-12-29 | as built (#70): a script's films are shown, with their fades, and skipped |
| 0.11.4 | 2026-12-29 | characters stand on a door, lift or script's mover as the player does, and one it can't take is not put into the world (#88) |
| 0.11.3 | 2026-12-29 | New: a climber isn't held by a curved wall (#85) |
| 0.11.2 | 2026-12-29 | what breaks explodes and throws pieces (#67) |
| 0.11.1 | 2026-12-29 | as built (#86): an Elite Force door or lift goes by its model's bounds a unit wider each way, not its solid brushes, the other way if the lip is longer, and takes the player on it with it |
| 0.11.0 | 2026-12-29 | as built (#66): turrets aim and fire as R-EF-010 says |
| 0.10.21 | 2026-12-29 | as built (#84): a scene shown by a script's camera can be skipped; it is run fast and unheard until the camera is given back |
| 0.10.20 | 2026-12-29 | as built (#76, #77): Elite Force's doors turn by script, wait their delay and fire their targets, and a trigger fires its target2; a door turned by a script is no longer skipped (#76) |
| 0.10.19 | 2026-12-29 | as built (#54): the photon burst's second shot seeks, the scope zooms as the game's does, stations that run out show their used-up model, and level scripts set armour and the weapon held |
| 0.10.18 | 2026-12-29 | as built (#44): what enemies come by and attack with, ten hits until the Borg adapt, the drives by name; characters hold their weapons; cover is #80 |
| 0.10.17 | 2026-12-29 | as built (#71): Elite Force's doors open on approach, with this game's speed, wait, flags and harm |
| 0.10.16 | 2026-12-29 | as built (#58): Elite Force asks for the skill when a map is started, New Game starts the first map, and the skill decides which entities are there |
| 0.10.15 | 2026-12-29 | New R-EF2-008: The game's own screens tell what has happened |
| 0.10.14 | 2026-12-29 | as built (#59): tools/build_macos.py is removed; build_bundle.py makes the apps |
| 0.10.13 | 2026-12-29 | as built (#57): objectives, mission text, music, delayed script and slowed time follow the scripts |
| 0.10.12 | 2026-12-29 | As built (#55): doors, sounds, triggers and usable brushes do what the maps' keys say |
| 0.10.11 | 2026-12-29 | Characters' health is the map's or their class's, not the lists'; the test cases name the census and what the unit tests do (#42) |
| 0.10.10 | 2026-12-29 | as built (#50): placed models are solid, break and are used, and turrets and cargo barrels are drawn |
| 0.10.9 | 2026-12-29 | As built (#56): cameras go along tracks, keep their distance and fly recorded flights; a scene can be saved |
| 0.10.8 | 2026-12-28 | as built (#43): consoles give a little at a time, saves keep what was taken, an empty weapon gives way; as built (#43): four files the tables name are missing from the data |
| 0.10.7 | 2026-12-28 | New R-EF2-007: The player's display shows the radar and marks what the player looks at |
| 0.10.6 | 2026-12-28 | Placed models as built: skins, first frame, or going round their frames where the map marks them (#8) |
| 0.10.5 | 2026-12-28 | As built (#9): scripts run before there are characters or models, are never held up by a character, and go on after a load |
| 0.10.4 | 2026-12-28 | as built (#48): every Elite Force map gives footing; usable brushes are solid while there, and origin-brush models stand where they are drawn |
| 0.10.3 | 2026-12-28 | as built (#30): one set-up window for every game |
| 0.10.2 | 2026-12-28 | as built (#40): TC-1 names its two tests; full screen hides the Dock and menu bar while the pointer is held |
| 0.10.1 | 2026-12-28 | as built (#7): a map opened from the list starts where play begins, passing over a start with no room or someone in it; borg5, dn2 and dn8 fail, their platforms not yet solid where they stand |
| 0.10.0 | 2026-12-28 | New R-EF-005: Elite Force's player moves as the game sets it |
| 0.9.0 | 2026-12-28 | New R-EF2-006: A character the player kept off its place goes there once they move |
| 0.8.0 | 2026-12-28 | New R-EF2-005: A death thread named too late still runs, once |
| 0.7.0 | 2026-12-28 | New R-EF2-004: A round player is held by a curve only where they touch it |
| 0.6.0 | 2026-12-28 | as built (#6): Elite Force's own package; its walk check and the app builder's test run in the gate; New A-EF-001: Elite Force package |
| 0.5.0 | 2026-12-28 | New R-GEN-008: A background run leaves the screen and the pointer alone |
| 0.4.10 | 2026-12-28 | as built (#33): Enter presses the current button on every menu; the save screens' own Load, Save and Delete buttons act on the current row, and deleting asks first |
| 0.4.9 | 2026-12-28 | as built (#35): the package declares Elite Force II's data file, screen, entity class and animation names |
| 0.4.8 | 2026-12-28 | As built (#34): the gate also checks shared code for names of one game's data |
| 0.4.7 | 2026-12-28 | as built (#19): one list of saves for the main menu and a level, worked by keyboard too, scrolling, and saying when it is empty or a save can't be read |
| 0.4.6 | 2026-12-28 | as built (#18): the game loop's steps are in src/arena/viewer/ |
| 0.4.5 | 2026-12-28 | as built (#4): no shared file names a game, so the boundary check holds no list and R-GEN-001 C4 is retired |
| 0.4.4 | 2026-12-28 | as built (#31): a game declares what its solids do differently (collision::Rules) |
| 0.4.3 | 2026-12-28 | as built (#3): each game declares how its world is drawn; the renderer names no game |
| 0.4.2 | 2026-12-28 | as built (#2): start-up takes set-up commands from the active game; the data folder and settings writes are shared in src/setup.rs; as built (#2): the mixer names no game |
| 0.4.1 | 2026-12-28 | as built (#20): Alice's everyday checks run in the gate, the slow and windowed ones in its alice stage, known failures are counted |
| 0.3.3 | 2026-12-28 | as built (#29): a named data folder that is missing fails the gate, and the engine gets full paths |
| 0.3.2 | 2026-12-28 | Specification audit (#15): test case names the tests and checks that exist; Specification audit (#15): acceptance brought in line with the feature's criteria; New R-GEN-006: Maps and models are exported; New R-ALICE-001: Alice runs on her own game code; New A-GEN-008: Extractor; New A-GEN-007: Script world and characters; New A-GEN-002: Game data and format readers; New M-GEN-002: Settings and key bindings; New M-GEN-003: Remembered data folder; New M-GEN-001: Saved game of the shared loop; New M-ALICE-001: Alice's saves and preferences |
| 0.3.1 | 2026-12-28 | as built (#14): C4 names the levels the check can run |
| 0.2.1 | 2026-12-28 | as built (#1): the entry point exception is src/main.rs calling a game's run; C4, the listed counts may only shrink |
| 0.1.0 | 2026-01-01 | Initialized |
