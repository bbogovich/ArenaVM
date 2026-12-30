# Compiled level scripts

## What

The first Elite Force's levels are run by compiled scripts (`real_scripts/**/*.ibi`). ArenaVM reads every one
and runs them as the level is played: tasks, waits, signals, loops, conditions and random choices, on the
entities they name. Movers, switches, sounds, cameras, fades, the player and
[characters](elite-force-characters.md) follow them. What isn't done yet is counted and said once, and the script goes on. This is another language
than Elite Force II's [level scripts](../architecture/level-scripts.md), and shares no interpreter with them.

Items: R-EF-004; SCR-EF-01; A-EF-001.

## Doors, sounds, triggers and usable brushes

What the maps' keys ask of these, past the scripts, read from the maps and from the game's program without running
it:

| Thing | What it does |
|---|---|
| `func_door` `team` | Doors of one team open and close together, touching or not |
| `func_door` `soundset` | Its start, move (looped) and stop sounds, from the set of that name in `sound/sound.txt` |
| `func_door` with no `targetname` or `health` on any of its team, without flag 128 | Opens for the player or a walking character who touches one volume round the team, 120 units out on each side of the thin way, and shuts `wait` seconds after; it waits while someone is there |
| Flag 16 on such a door | Within that volume, only for one within 72 units of the team's middle who is going at it, or within 32 |
| `func_door` `angle`, `lip` (8) | It travels its model's size along the direction, a unit wider each way as the engine holds model bounds (`ef1/doors.rs`), less `lip`, whatever of it is solid; less than nothing takes it the other way |
| A player standing on a `func_door` | Moved with it, unless that would put them inside something (`Door::carries`, `Door::under`, `work_doors`) |
| A character standing on a `func_door`, or on what a script moves | Moved with it, living or dead, unless the world is in the way ([lifts](lifts.md)) |
| `func_door` `speed`, `wait`, `dmg`; flags 1, 4, 8, 32 | 400; 2 s (0 is 2, below 0 stays open); 2; starts open; harms on and doesn't reopen; stays open; locked |
| A door on approach shutting on someone | `dmg` harm, and it opens again unless flag 4 |
| A script's `move` on a door | The door glides there over the script's time, with the same sounds |
| A script's `rotate`, or a `move` with angles, on a door | The door turns about its origin over the time, is solid where it turns to, and lets sight and sound through while turned. Angles of nought on a door that isn't turned are no turn |
| `func_door` `delay` (the team's first door, whole seconds: `.5` is 0) | So long after it is wanted before it moves. Every call begins the wait again, so a door on approach with a delay opens only once the one at it has stepped out of its volume |
| `func_door` `target`; `opentarget`, `closetarget` | `target` of the team's first door goes off as the team sets off to open from shut; a door's `opentarget` as it arrives open, its `closetarget` as it arrives shut |
| `trigger_multiple` `target2`, `speed` | Fired once, `speed` seconds (none: 1) after the player was last in it; while that is awaited the trigger does nothing else when gone into again |
| `soundset` on a trigger or the world | The ambience the player hears from then on |
| `soundset` on a `target_speaker` | Looped, and waves now and then, within the set's radius |
| `soundgroup` on a `target_speaker` | One of `sounds` files at random, not again within `wait` |
| Trigger spawn flag 2 | Only for one who faces the trigger's `angle` |
| Trigger spawn flags 1, 16; `team`; `NPC_targetname` | For the player only; for characters only; for that side; for the one called so. None of them: for the player and every living character |
| `trigger_hurt` | `dmg` (5) each second with flag 16, else each `wait` (0.1 s). Flag 1 starts it off; flag 2 lets a use switch it, and `target_activate` and `target_deactivate` do |
| `target_counter` `target2` | Fired by each count but the last |
| `func_usable` | Flag 128: the player's Use, 64 units ahead, uses it. Flag 8: it stays, its use runs `usescript` and fires its targets, and it answers no more for `wait` seconds (none: ever). Without 8 a use takes it away or puts it back. With `health`, every hit uses it until the health is gone; a script's `SET_HEALTH` gives it health again |
| `func_breakable` | Breaks by hits that use up its `health` (none given: 10), or by being set off, and is gone: its targets go off, and it does `splashdamage` within `splashradius`. Flag 1: hits do nothing to it. Flag 64: being set off does nothing to it. What the flags mean, the 10 and which sound it makes are assumed |
| `func_wall` | There or not: flag 1 starts it away, and each use turns it over |
| `trigger_teleport` | Takes the player to its target while it is on (flag 128 starts it off, a use or a script switches it); they face the way the destination says |
| `misc_model_stasis_control_switch` | The player's Use sets off its targets, once; with flag 1 only something else can |
| `misc_model_breakable` without flag 8, once broken | Can be mended: it is whole again, and its `target2` goes off |
| `ambient_etherian_fixits` | Menders. They rest about their place, fly at `speed` (100) to what is broken within 1,024 units and in sight, and mend it in 1.5 s |
| `ambient_etherian_fliers` | Fireflies that fly along their path. A shot scatters them, which sets off their `target2` |
| `target_random` | Uses one of the things its target names, each as likely as the next; with flag 1 only once |
| `trigger_location` | Does nothing by itself: its `message` is what `SET_LOCATION` answers for a character inside it |
| `ref_tag` with a `target` | Faces it, whatever its own angles say. Most of the scenes' cameras are aimed so |
| A spawner's last character | The spawner's `target` goes off as it comes, its `closetarget` as it dies |

Stasis doors, platforms, trains, timers and brushes that bob, turn or swing: [brushes that move by themselves](moving-brushes.md).

The five brushes the maps mark for the player's hand (flag 128) name neither a target nor a script, so a press on
one only holds it for its wait.

## How

1. **Reading.** `ibi::Script::read` turns a file's blocks into a flat list of commands (`Op`). An unknown command, or members
   that don't fit it, is an error. `--arena-level-script-check` reads every script of the data and counts the commands and the
   keys `set` is given, and makes every kind of character the maps place; the gate runs it. A script may write a key
   without its `SET_`, and shorten a few further (`navgoal`, `bState`): `icarus::full_name` gives the one name used from there on.
2. **Running.** `icarus::Machine` holds the sequencers, one for each entity that has a script, and their
   tasks, signals and variables. It knows no level: it asks a `Host` for names, values and time, and to do an `Act`.
   Everything it keeps can be saved.
3. **The level.** `level::Scene` is that host. It starts the scripts the map names: the world's `spawnscript` first, then what the
   player's start sets off, then those of triggers and `target_scriptrunner`. A name several share means one who is there before
   one still to be brought in (`level.rs`, `come_first`), at the start and after a load alike.
4. **What goes off.** With `Rules::level_scripts` declared, `World::fire` only notes what goes off (`World::stage`). `level.rs`
   decides what its class does, and hands movers and plain chains of targets back to the shared code (`fire_plainly`).
   At most 512 things go off in a tick. The shared mover notes what a door did in the tick (started, opened, shut) in
   `Stage::doors`; `level/ways.rs` fires the targets for that, and a trigger's `target2` when it is due. Both are
   in the saved game.
5. **Characters.** `characters::act` is the only way to [them](elite-force-characters.md). A walk lasts until the character is there
   (`Machine::arrived`); what isn't done yet counts as over at once, so no script hangs. A character's lines are heard, and waited for as
   long as they last. `SET_TELEPORT_DEST` puts one at a place at once; while someone else stands there, they and their script wait.
   Setting an animation never holds a script up; waiting for the task it was set in does (issue #104). `posing.rs`
   notes what was asked of legs and torso, and `Poses::waits` works out from the character as it is whether that is still going on:

    | Asked | Over |
    |---|---|
    | A clip | When it has gone once through, also one that goes round |
    | A clip and then a hold (`SET_ANIM_HOLDTIME_…`) | When the hold is over, shorter or longer than the clip |
    | A hold below 0 | When another clip is played there |
    | A clip the model lacks; anything of one who is dead or gone | At once |
    | Any | As soon as another clip plays on that part: a new one asked for, crouching, a death |

    So nothing has to be told of a wait's end, and none can be forgotten. A script that runs 256 commands in a tick
    without waiting stops there until the next, and until it waits it is left out of the trace.
6. **The camera.** `level/camera.rs` keeps where it is, which way it is turned and how wide it sees, and moves it a little each frame:
    - *Move, pan, zoom* go evenly from one value to the next in the time given. A move takes the camera off its track or flight;
      a pan ends the following.
    - *Track* leads it along `path_corner` entities, each naming the next as its target. It heads for its corner little by little
      (a tenth of a second is the measure), so it rounds the corners, and looks every tenth of a second whether it is within
      16 units. A track's speed is in units per tenth of a second, a corner's own `speed` in units a second; a corner's `radius`
      sets the distance. What else a corner names goes off as the camera passes. At the last corner the camera stays.
    - *Follow* turns it to the middle of a camera group, at once or little by little: at speed *s* it covers a share
      of *s*/10 of what is left each second (continuously).
    - *Distance* counts only on a track with a group followed: the camera is put that far from them, and while they move its
      speed along the track is raised or lowered to keep it so.
    - *Path* flies it as recorded. If it follows a group, the flight moves it and the group turns it.
7. **Recorded flights.** `level/flight.rs` reads `real_scripts/<name>.rof`: the letters `ROFF`, the version 1 and the number of steps
   (a float), then for each step six floats, how far it moves (x, y, z) and turns (pitch, yaw, roll). There are ten steps a second, and
   it goes evenly between them. `play` flies a thing from where it stands, and the script's task ends with the flight.
8. **What the player is told.** `level/mission.rs` takes the keys for objectives and tactical notes (their words from
   `ext_data/objectives.dat` and `tactical.dat`), mission text (`@key` from the level's `extra.pre`, failures from
   `sp_ingametext.dat`), the music, the delayed script and the slowing of time; also the map's `music`, `target_play_music`,
   `target_print` and a trigger's `message`. It fills the shared objectives, centred text and time scale, and asks for music with an
   event the audio takes as a file name. An objective's state also goes into the game's variables, which the level change carries.
9. **Not done yet.** Each such command or key is counted in `World::deferred` and printed once. [Films](films.md) are shown.
10. **Saving.** `Save::level_scripts` holds the machine, the delays, the camera with its track or flight, the things in flight and what has been set off. A script goes on in
   the middle of a wait or a line. A save from before this has none, and its level starts its scripts anew.
    Since issue #107 it also holds whom each name means (`Kept::names`, in order, as a script means the first who has come), and
    who waits to come unseen is told the world again (`World::watched`), so that such a one comes once. For a save
    without names, `names()` works them out from the map, those who have come first.
11. **Whom a trigger is for.** `World::tick` finds who is in a `trigger_once` or `trigger_multiple`: the player, and with level scripts
    every living figure, by its box, walking or standing. Whether it is for them the game says (`LevelScripts::answers`,
    `level/touching.rs`): flag 1 the player only, 16 characters only, `team` one side, `NPC_targetname` the one called so (37 triggers in
    13 maps), and else anyone. `names()` leaves that key out for classes that begin with `trigger_`: a script that names the
    character means the character. Whoever touched it is its activator.
12. **The dead and the gone** (`level/ending.rs`; issues #113, #115). As in the game's library, whoever dies runs its `deathscript`, and one the
    player's side killed its `ffdeathscript`; with neither, all its scripts end there and then. Those of a character who is taken away
    always end. Until then the scripts of the dead ran on.
13. **Called and told in one step** (`Machine::hand_over`, `level/bringing.rs`; issue #113). A script that uses the place where a character
    comes from often tells the character something in the next command. The library brings one who has no delay within the use
    (`0x2009c9bf`), so the next command finds the character. Here the character comes a little later in the same tick, so what it is told
    waits with the place (`Host::there` says `There::Soon`) and passes to the character, after what its own script does at once. Told
    anew (`flush`), it drops the rest of its own script. What is told before the call reaches nobody and is lost, as in the library,
    where nobody goes by that name yet; a place that has a name of its own runs what it is told by that name.

```mermaid
flowchart LR
    M["map: triggers, targets, start"] -->|World::fire| Q["World::stage.fired"]
    Q --> L["level::Scene::set_off"]
    L -->|usescript, spawnscript| I["icarus::Machine"]
    I -->|Act| H["level::Scene (Host)"]
    H --> W["World: movers, camera, fade, sound, player"]
    H --> C["characters::act"]
    H -->|use| Q
    L -->|fire_plainly| W
```

## Where

| File | Symbols |
|---|---|
| `src/games/ef1/ibi.rs` | `Script`, `Op`, `Shot`, `path_of`, `census` |
| `src/games/ef1/icarus.rs` | `Machine`, `Host`, `Act`, `Value`; `Host::begun`, `pending` |
| `src/games/ef1/posing.rs` | `Poses`: `asked`, `waits` |
| `src/games/ef1/level.rs` | `SCRIPTS`, `Scene`, `USED_TRIGGER` |
| `src/games/ef1/level/ways.rs` | `door_targets`, `doors`, `awaits`, `quiet`, `second_targets` |
| `src/games/ef1/level/camera.rs` | `Camera`, `Track`, `Follow`, `Distance`; `Scene::camera`, `show` |
| `src/games/ef1/level/flight.rs` | `Recording`, `Flight`; `Scene::play`, `fly` |
| `src/games/ef1/level/mission.rs` | `Mission`, `Told`; `Scene::mission`, `tell`, `recall`, `music` |
| `src/games/ef1/level/touching.rs` | `answers` |
| `src/games/ef1/level/jumping.rs` | `Scene::jump`, `jump_waiting` |
| `src/games/ef1/level/fixits.rs`, `fliers.rs` | `Mends`, `Flies`, `CLASS`, `fixture` |
| `src/games/ef1/level/ending.rs` | `Scene::died`, `bury` |
| `src/games/ef1/whereabouts.rs` | `place`, `chosen` |
| `src/arena/teleports.rs` | `Teleport`, `taken` |
| `src/audio.rs` | `track` |
| `src/games/ef1/doors.rs` | `setup`, `apply`, `volumes` |
| `src/arena/approach.rs` | `Manner`, `Visitor`, `Door::called`, `Door::meet`, `Door::shape`, `Door::under`, `turn_to`, `take`, `World::visitors` |
| `src/games/ef1/sounds.rs` | `Sets`, `Playing` |
| `src/games/ef1/breakable.rs` | `health`, `set_off`, `shatter` |
| `src/games/ef1/usable.rs` | `Uses`, `prepare` |
| `src/arena/movers.rs` | `Door::team`, `Glide`, `Door::shift` |
| `src/games/ef1/characters.rs` | `is`, `act`, `undone` |
| `src/games/mod.rs` | `LevelScripts` (`movers`, `hurries_scenes`: [a scene skipped](scene-skipping.md#a-scene-run-fast)), `Rules::level_scripts` |
| `src/arena/script/stage.rs` | `Stage`; `World::fire_named`, `fire_plainly`, `send`, `look_from`, `fade_over`, `say_sound` |
| `src/arena/script/savestate.rs` | `Save::level_scripts` |

## Why

- **The queue in between.** Shared code fires targets from many places. Noting them and working them off in one place gives the game its own
  classes without naming them in shared code, and keeps a chain that sets itself off from recursing.
- **One narrow way to characters.** Issue #42 put characters behind it and changed no caller.
- **Not Elite Force II's camera path.** That one passes through its nodes on a smooth curve, at speeds counted in nodes. This one
  chases corners with a heading that lags, and its way depends on its speed, so the two share no code.
- **Small fixed steps.** The heading is worked out in steps of at most a hundredth of a second, so the way hardly depends on the frame rate.
- **`start.rs` still reads the opening scripts.** Where a map opened from the list begins is needed before anything runs, by the walk
  check too, so it stays.

## Assumed

- How menders' and fireflies' lights look and move, and that fireflies leave alone a player who shoots at them.
- A door's clearance (flag 32) is never held, so it stays shut (only the multiplayer tour's doors carry it).
- A second target is put off only by a player the trigger would count (its facing and use-button flags) or by a character it is for; the game
  counts anyone touching.
- No map's door has `health`, so it is not read.
- A name or health on any door of a team counts for all of it;
  its flags are the first door's. A character walking counts as going at a door.
- A map opened without a choice plays on medium (the skill asked for: [skill levels](skill-levels.md#the-first-elite-force)).
- There is one delayed script for the whole level.
- A text stays a few seconds, a scrolling one moves a line every 1.5 s; which failure has which words.
- Spawn flag 128 keeps a trigger off until something turns it on.
- `target_change_parm` gives its values to whoever set it off.
- A pan's direction counts by its sign.
- Characters' eyes are as high as the player's when a camera follows them.
- Whom a camera follows stands still below 3 units a second; its distance is then left as it is.
- A flight that turns the camera adds its turns to the way the camera faced.
- A camera's shake is felt at full strength for its whole time, as many degrees either way as its number.
- A use by hand is for the player only, and so is a trigger to be fired in (flag 8), which goes off for the player by walking in:
  the game asks that they fire.
- The order of a door set's waves (start, move, stop), and how often a speaker's set plays its random waves.
- One killed or removed by its own script lets that go on to where it next waits.
- An animation's hold of 0 is over at once. A character without its model is waited for a second at most.
- One script names a `set` key by asking for its value; the key itself is meant.

## How to test

| Test | Expect |
|---|---|
| Unit tests in `src/games/ef1/ibi.rs`, `icarus.rs`, `level.rs`, `level/`, `things_tests.rs`, `sounds.rs`, `doors.rs`, `src/arena/approach.rs` | Pass |
| The same data, `--map scav2`, a drive that faces and walks to the doors at 544 40 and 280 392 | They open as the player nears them and let him through |
| `--map forge5`, stand at 0 1310 -1578 facing +y and `use` | The lift carries the player from -1582 to its stop above |
| `--map dn6`, `use` the panel at -1095 2180 180 and get on the platform at -1264 1960 | It carries the player down |
| `--map voy7`, `use` at 397 8 60, then look at 428 -39 106 | The locker lid swings up and the lower door down |
| `--map _holodeck_proton`, `use` facing -x at -3150 -2304, then look away | `target2`: `lift` goes off a second later, and a second after that the lift comes down |
| `--map voy14`, walk from 1540 1192 to the quarters doors | `identify` goes off as they start to open |
| `--map voy16`, stand at 1061 1250, then at 1141 1250 | `cargo2doors` open, then shut, and `sparkies` goes off as they arrive shut |
| Unit tests in `src/arena/teleports.rs`, `src/games/ef1/going_tests.rs`, `whereabouts.rs`, `level/jumping.rs` | Pass |
| `arenavm --data <BaseEF> --arena-level-script-check` | Last line `1918 of 1918 level scripts read whole`, the number of commands, and `122 of 125 kinds of characters whole` |
| `src/games/ef1/level/kept_tests.rs` | Pass: what a save in the middle of a script keeps, and whom a name means |
| `src/games/ef1/level/touching_tests.rs` | Pass: whom a trigger goes off for |
| `src/games/ef1/posing_tests.rs` | Pass: each rule of what is waited for |
| The [survey of the scripts](../testing.md#survey-of-elite-forces-scripts), before and after a change | No script stops where it went on before, but `voy1/seven` and `voy2/crew1_working` stay at a hold below 0 that nothing ends, as in the game's program |
| `--map voy2`, its first scenes, with `ARENAVM_TRACE_SCRIPTS=1` | `garren` starts `BOTH_CONSOLE2` again every 3.3 s, its clip's 33 frames at 10 a second |
| The same data, `ARENAVM_TRACE_SCRIPTS=1`, `--map tutorial` | Each command as it runs, with its time and entity |
| The same with `borg1` and `voy5` (their scenes begin by themselves; `borg1`'s track comes 105 s in) | `the camera reaches …` for `intro_path1` to `6`, and `camera1_t1` to `4`; captures show the shot going along |
| The same with a drive that puts the player at 904 -1144 -30 in `dn4`, or at 638 -382 240 in `forge2` | `dn4`: the track, then a recorded flight at 13.7 s; `forge2`: `endtrack` at 60 s |
| The same with a drive to 785 -730 150 and `use` in `holodeck` | Its cuts, then at 53 s the track that keeps 64 units off two characters. Since the characters walk it moves with them, from x 299 to 706 between 63 and 71 s of play |
| `borg1` played on, holding `+objectives_score` | Its scroll text, `music/borg1.mp3`, then its objectives and notes listed |
| A script run from a saved game (a `Script` added to `level_scripts.later`): `borg1/objective`, `borg3/timescaler` and `gomunro`, `_brig/poormunro`, `common/endlevel`, `voy13/telsiafindmunro`; into the trigger on `forge3` | Objective done; time 0.1 and back, `loss.mp3` then `elite10`; the failure and new-area texts; the delayed script set and called off; the message |
| `save` in a drive on `voy5`'s track or in `dn4`'s flight, then `ARENAVM_LOAD` | The camera goes on from where it was: at the same moments it is within a unit of the unbroken run |
