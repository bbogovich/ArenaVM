# Borg sphere 2b: generators 1 and 2 (`m1l2b-borg_sphere`)

| | |
|---|---|
| Part of | Mission 1, Borg sphere, one of the two branch maps after [`m1l2a`](m1l2a-borg_sphere.md) |
| Reached from | [`m1l2a-borg_sphere`](m1l2a-borg_sphere.md) (west exit), or [`m1l2c-borg_sphere`](m1l2c-borg_sphere.md) after its generator is down |
| Leads to | [`m1l2c-borg_sphere`](m1l2c-borg_sphere.md) on a first visit; [`m1l3-borg_boss`](m1l3-borg_boss.md) on a second |
| Script | `maps/m1l2b-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the shared `global_*` scripts |
| ArenaVM status | Played in the real loop as the first branch map, from `m1l2a` to `m1l2c` (`scripts/drives/ef2/m1l2b-borg_sphere.drive`, November 2026). |

## What happens

The team (Munro, Chell, Telsia) arrives on an upper level and takes a lift (`MainLift`) 1856
units down to the generator decks. The lift's call volume requires both Chell and Telsia to be
inside before it moves. This map holds two of the three dampening-field generators, each
behind its own green forcefield:

1. Shoot the power cup feeding generator 1's field (`Generator1FieldPower`, at about
   (-2546, 2752, -1469)). A short camera shot shows the field (`Generator1Field`) fail.
2. Walk up to the generator (`Generator1Trigger`): Chell runs to it with her tricorder, then
   the generator's panel opens (`Generator1ButtonTrigger`). The player holds the tricorder to
   `Generator1Puzzle`, a tricorder modulation puzzle (`globalTricorderMod`, one wave).
3. Solving it runs `Generator1_TurnOff`: the generator overloads, more Borg beam in, and a
   second power cup is destroyed by script, removing `PathGenerator2Field` so the way to
   generator 2 opens.
4. Generator 2 repeats the pattern: shoot `Generator2FieldPower` at (-766, 958, -1443), then
   `Generator2Trigger`, its panel and `Generator2Puzzle`. Solving it runs `Generator2_TurnOff`.

If Chell waits more than 20 seconds at a panel, she prompts the player to use the tricorder.

What happens after generator 2 depends on whether this is the first or second branch map; see
Branches.

The ending scene (`EndingCinematic`, used only on a second visit) shows the team together,
Munro reporting in, and all three beaming out, then `LevelEnd` spawns a `trigger_changelevel`
to `m1l3-borg_boss` and fires it.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell | `char/hazardteam_chell-voyager.tik` | Teammate, immortal; works each generator with Munro |
| Telsia | `char/hazardteam_telsia-voyager.tik` | Teammate |
| Tuvok | `char/starfleet_tuvok-voyager.tik` | Voice over the comm |
| Munro, Chell, Telsia end-scene copies | `Munro_EndCinematic`, `Chell_EndCinematic`, `Telsia_EndCinematic` | Hidden until the ending scene |
| Chang | `chang`, `Chang_EndCinematic` | Removed at start |
| `munro_assimilate` | `char/hazardteam_munro-assimilate.tik` | Used by the death scene |

The script sets the player's model to `models/char/munro_voyager.tik`.

## Enemies

14 Borg drones are placed and 17 `func_spawn` spawners beam more in (groups 1, 3, 4 and 5).
Seven spawners name TIKIs that are not in the game's pak files: six `Group5` spawners use
`char/borg_drone-male-claw.tik` and one uses `char\borg_drone-female-clamphand.tik`. What the
original game does with them is not known. A trigger near the foot of the lift
(`disableGroup1Borg`, at (-2324, 2012, -1260)) removes five of group 1's drones.

## Branches

Mission 1's second section is split over three maps. `m1l2a` has two exits, west to `m1l2b`
and east to `m1l2c`, and the player picks one. Neither exit is locked by the script.

One flag, `game.m1l2_SecondLevelComplete`, decides how each branch map behaves. `m1l2a` sets it
to 0. The branch map visited first sets it to 1 when its last generator goes down:

| | First branch map (flag 0) | Second branch map (flag 1) |
|---|---|---|
| `m1l2b` | Generators 1 and 2 count as the first and second generator. After generator 2 the script destroys `PathGenerator3FieldPower`, removing `PathGenerator3Field`, which opens the way to `triggerChangeLevel_m1l2b_to_m1l2c`. Sets the flag to 1 | Arrives at the `m1l2c-to-m1l2b` start; `PathGenerator3Field` is removed at load and the team is placed near the start. Generator 1 counts as the second generator and generator 2 as the third; after it the ending scene plays and the level changes to `m1l3-borg_boss` |
| `m1l2c` | Generator 3 counts as the first generator. After it the script destroys `PathGenerator1FieldPower`, removing `PathGenerator1Field`, which opens the way to `triggerChangeLevel_m1l2c_to_m1l2b`. Sets the flag to 1 | Arrives at the `m1l2b-to-m1l2c` start; `PathGenerator1Field` is removed at load. Generator 3 counts as the third; after it the ending scene plays and the level changes to `m1l3-borg_boss` |

So the two maps link to each other, but each link is used once. Each crossing lands at the
other map's junction start (`m1l2c-to-m1l2b` at (-3168, 2832, -1536) here, `m1l2b-to-m1l2c` at
(-3168, 3280, -1528) in `m1l2c`), and that start's `thread` (`setup_m1l2c_to_m1l2b` here)
removes both the crossing back and the `trigger_exit` on arrival. The sequence is always
`m1l2a`, one branch map, the other branch map, then `m1l3-borg_boss`, which the second branch
map reaches by script. Both maps load the same objective list and generator objectives
(`FindGenerator1` to `3`), which count generators in the order they fall, not by map.

The entity data's `trigger_changelevel` volumes are:

| Map | Volume | Goes to | Spawn spot |
|---|---|---|---|
| `m1l2a` | at (-608, 2336, 416) | `m1l2b-borg_sphere` | `m1l2a-to-m1l2b` |
| `m1l2a` | at (1536, 3616, 448) | `m1l2c-borg_sphere` | `m1l2a-to-m1l2c` |
| `m1l2b` | `triggerChangeLevel_m1l2b_to_m1l2c` at (-3168, 3480, -1424) | `m1l2c-borg_sphere` | `m1l2b-to-m1l2c` |
| `m1l2c` | `triggerChangeLevel_m1l2c_to_m1l2b` at (-3168, 2720, -1436) | `m1l2b-borg_sphere` | `m1l2c-to-m1l2b` |

The `Telsia survived` checks (`game.mission1_telsia_survived`) are commented out in all three
scripts, so Telsia is always present.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit, first visit | `triggerChangeLevel_m1l2b_to_m1l2c` | Behind `PathGenerator3Field` (at (-2904, 2336, -1264)) until generator 2 is down; the field's position suggests it blocks the corridor to the junction |
| Exit, second visit | Script `LevelEnd` | After generator 2 and the ending scene |
| Marker | `trigger_exit` `m1l2b_exittrigger` at (-3168, 3136, -1428) | `init` tries to make an exit trigger untriggerable and `Generator2_TurnOff` to make it triggerable again, but both use the name `m1l2c_exittrigger`, which is not in this map, so `m1l2b_exittrigger` is never switched. This looks like a copy from `m1l2c`'s script |
| Gates | `Generator1Field`, `Generator2Field`, `PathGenerator2Field`, `PathGenerator3Field` | Green forcefields; the first two drop when their power cups are shot, the others by script |
| Terminals | Health at (-2595, 2206, -1489), energy at (1059, 2980, -1486) | |
| Secrets | None | No `trigger_secret` or collectible in the entity lump |

## ArenaVM status

- November 2026, real game loop as the first branch map (`scripts/drives/ef2/m1l2b-borg_sphere.drive`,
  no teleports, no god mode): the main lift waits for Chell and Telsia and carries all three down
  1856 units. Generator 1's power cup can only be hit crouched, from (-2506, 2728). Walking into
  `Generator1Trigger` sends Chell to her waypoint; the panel opens about 25 s later, and holding
  Use at `Generator1Puzzle` solves it (generator 1 done at 102 s). Generator 2's power cup is shot
  from (-822, 1030); generator 2 done at 197 s, and the way north-west to the crossing opens into
  `m1l2c` (about 260 s).
- November 2026: the generator puzzles now solve. Two engine faults stopped them: setting a
  puzzle's failed thread (`puzzleobject_failedthread`) marked it solved with nothing run, and
  puzzles with no model couldn't be used. After `m1l2c`'s generator, the visit check modulates
  both generators here and `LevelEnd` changes level to `m1l3-borg_boss`.
- `--arena-visit-check m1l2b-borg_sphere` (staged, not a play-through): walked the generator 1
  sequence and held the tricorder to its panel; `findgenerator1` was marked done at 40 s. It
  stopped at 85 s with no triggers left and 4 threads waiting: the two power-cup damage waits
  (`generator1fieldpower_wait`, `generator2fieldpower_wait`, never shot by the check) and the
  generator 2 animation loop. Group 5's beam-in reported the missing
  `borg_drone-male-claw.tik`.
- ArenaVM ignores `spawnspot` and picks the `info_player_start` whose targetname sorts first,
  so this map always starts at `m1l2a-to-m1l2b`, even when arriving from `m1l2c`. Start-point
  threads (`initializeObjectives`, `setup_m1l2c_to_m1l2b`) do not appear to run. The
  second-visit path is therefore not reproduced yet.
- The tricorder modulation puzzle is solved by holding the use key (see
  [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data: the map's entities (read from the BSP's entity lump), the level
script, `global/objectiveslist.txt`, and the dialogue under `loc/Eng/dialog/`. No dialogue or
script bodies are copied here.
