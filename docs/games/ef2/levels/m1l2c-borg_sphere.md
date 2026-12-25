# Borg sphere 2c: generator 3 (`m1l2c-borg_sphere`)

| | |
|---|---|
| Part of | Mission 1, Borg sphere, one of the two branch maps after [`m1l2a`](m1l2a-borg_sphere.md) |
| Reached from | [`m1l2a-borg_sphere`](m1l2a-borg_sphere.md) (east exit), or [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md) after its two generators are down |
| Leads to | [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md) on a first visit; [`m1l3-borg_boss`](m1l3-borg_boss.md) on a second |
| Script | `maps/m1l2c-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the shared `global_*` scripts |
| ArenaVM status | Played in the real loop as the second branch map, from `m1l2b` to `m1l3` (`scripts/drives/ef2/m1l2c-borg_sphere.drive`, November 2026). The first-branch route (from `m1l2a`) is not driven. |

## What happens

The team (Munro, Chell, Telsia) arrives at the `m1l2a-to-m1l2c` start, (1504, 2640, 320), with
Chell and Telsia placed just behind it. This map holds the third dampening-field generator.
On the way to it:

- A plasma conduit (`plasmaConduit1`, at (1624, 3009, 384)) can be shot. It blows out a section
  of wall next to it (`Plasma1WallDamage`, a group of `func_explodingwall` pieces).
- A grate (`Grate1`, at (832, 3072, 68)) shows up in the tricorder's structural-integrity view
  and can be shot out. Doing so warps Chell and Telsia to waypoints at the lift
  (`SecondPathLift_Warp`).
- A green forcefield (`GreenField1`) drops when its power cup `GreenField1Power` at
  (577, 3111, -144) is shot, which also turns one drone (`Group5Borg3`) aggressive.
- A lift (`SecondPathLift`) takes the team about 1916 units down to the generator deck. Its
  call volume requires Chell and Telsia inside. Two `trigger_once` volumes can also lower it in
  two steps (504, then 1412 units); when each is meant to be used isn't clear from the script.
- A distribution node (`DisNode3`, at (684, 5398, -1514)) fires `DisNode3GroupEvent` when
  destroyed, disabling Borg group 3. `DisNode3_Wait` makes `$DisNode1` shootable rather than
  `$DisNode3`, apparently a slip copied from an earlier node script; there is no `DisNode1` here.

Generator 3 follows the same pattern as the two in `m1l2b`: shoot the power cup
`Generator3FieldPower` at (1641, 5453, -1525) to drop `Generator3Field`, walk up to the generator
(`Generator3Trigger`) so Chell starts on it, then hold the tricorder to `Generator3Puzzle`
(a one-wave modulation puzzle) to run `Generator3_TurnOff`.

After that the map behaves as the first or second branch map, decided by
`game.m1l2_SecondLevelComplete`. See [Branches in `m1l2b`](m1l2b-borg_sphere.md#branches) for
the full explanation. In short:

- **First branch map (flag 0):** generator 3 counts as the first generator (`FindGenerator1`).
  The script destroys `PathGenerator1FieldPower`, removing `PathGenerator1Field`
  (at (-2558, 5560, -1196)), which appears to open the way to the crossing into `m1l2b`. It sets
  the flag to 1 and makes `m1l2c_exittrigger` triggerable.
- **Second branch map (flag 1):** the player arrives at the junction start `m1l2b-to-m1l2c`,
  whose thread `setup_m1l2b_to_m1l2c` removes the crossing back and the exit marker.
  `PathGenerator1Field` is removed at load. Generator 3 completes `FindGenerator3`, the ending
  scene plays (the team regroups, Munro reports in, all three beam out) and `LevelEnd` changes
  level to `m1l3-borg_boss`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell | `char/hazardteam_chell-voyager.tik` | Teammate, immortal; works the generator with Munro |
| Telsia | `char/hazardteam_telsia-voyager.tik` | Teammate, immortal |
| Tuvok | `char/starfleet_tuvok-voyager.tik` | Voice over the comm |
| End-scene copies | `Munro_EndCinematic`, `Chell_EndCinematic`, `Telsia_EndCinematic` | Hidden until the ending scene |
| Chang | `chang`, `Chang_EndCinematic` | Removed at start |
| `munro_assimilate` | `char/hazardteam_munro-assimilate.tik` | Used by the death scene |

The script sets the player's model to `models/char/munro_voyager.tik`. Two `trigger_multiple`
volumes near the start switch the team's AI on and off (`AiTeamOn`, `AiTeamOff`).

## Enemies

14 Borg drones are placed and 6 `func_spawn` spawners beam more in (groups 1, 4 and 5). On a
first visit the script turns four spawners to face the other way, with a comment that this is
for the alternate path.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit, first visit | `triggerChangeLevel_m1l2c_to_m1l2b` at (-3168, 2720, -1436) | To `m1l2b-borg_sphere`, spawn spot `m1l2c-to-m1l2b`. Appears to sit behind `PathGenerator1Field` until generator 3 is down |
| Exit, second visit | Script `LevelEnd` | To `m1l3-borg_boss` after the ending scene |
| Marker | `trigger_exit` `m1l2c_exittrigger` at (-3168, 2976, -1436) | Untriggerable at start, triggerable after generator 3 on a first visit |
| Gates | `GreenField1`, `Generator3Field`, `PathGenerator1Field` | Green forcefields |
| Terminals | Health at (-2838, 5429, -1424), energy at (-520, 5078, -1486) | |
| Secrets | None | No `trigger_secret` or collectible in the entity lump |

The worldspawn entity carries stray `map` and `spawnspot` keys (pointing at `m1l2b`); they look
like editor leftovers.

## ArenaVM status

- November 2026, real game loop as the second branch map (`scripts/drives/ef2/m1l2c-borg_sphere.drive`,
  entered from `m1l2b`'s drive; no teleports, no god mode): arriving at `m1l2b-to-m1l2c`,
  `PathGenerator1Field` is already gone, so the corridor runs north and east along the lower deck
  to the room under the generator 3 power cup, which is shot through a window from
  (1500, 5500). `--arena-sight-check` finds no place to shoot it from (its corners sit in the
  wall); the real loop does. Back west at the generator, Chell starts on it and the panel takes
  Use held; generator 3 done at 90 s, the ending scene plays and the level changes to `m1l3`.
  Started directly at that spot instead, the second visit isn't set up (the flag comes from
  `m1l2b`), and the field blocks the corridor.
- November 2026: `ARENAVM_VISIT_FIGHT=1 --arena-visit-check 'm1l2c-borg_sphere$m1l2a-to-m1l2c'`
  shoots the field's power cup, waits for Chell's tricorder scene, modulates `Generator3Puzzle`
  and leaves for `m1l2b`. The visit check now tries a level's exits only after 30 s with nothing
  new to visit and nothing left for the fight hook to shoot.
- `--arena-visit-check m1l2c-borg_sphere` (staged, not a play-through): walked the lift and
  group triggers, then stopped at 55 s with 2 triggers left and 7 threads waiting. Five are
  damage waits for things the player must shoot (`generator3fieldpower_wait`, `grate1_wait`,
  `greenfield1power_wait`, `disnode3_wait`, and `globalcommon_ondamage` for the plasma
  conduit), and two are the generator's animation loop. No objective was shown or completed.
- ArenaVM ignores `spawnspot` and picks the `info_player_start` whose targetname sorts first,
  so this map always starts at `m1l2a-to-m1l2c`, even when arriving from `m1l2b`. Start-point
  threads do not appear to run. The second-visit path is not reproduced yet.
- `requiredentity` on the lift's call volume is not implemented.
- The tricorder's structural-integrity view and the modulation puzzle are simplified (see
  [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data: the map's entities (read from the BSP's entity lump), the level
script, `global/objectiveslist.txt`, and the dialogue under `loc/Eng/dialog/`. No dialogue or
script bodies are copied here.
