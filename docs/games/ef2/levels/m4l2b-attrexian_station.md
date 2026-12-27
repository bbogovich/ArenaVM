# Attrexian station 2b: the chief engineer and the power core (`m4l2b-attrexian_station`)

| | |
|---|---|
| Part of | Mission 4, Attrexian station, map 3 of 3 (`m4l1a`, `m4l1b`, `m4l2b`; there is no `m4l2a` map) |
| Reached from | [`m4l1b-attrexian_station`](m4l1b-attrexian_station.md), by script |
| Leads to | [`ent-deck8`](ent-deck8.md), by script (`cinematic_end_skipthread`); sets `game.globalMissionEnterprise` to 3 |
| Script | `maps/m4l2b-attrexian_station.scr`, with `maps/m4/m4l2b_dialog.scr` and the shared `global_*` scripts |
| ArenaVM status | Plays through from start to exit by a recorded route, with a player who can't die (25 December 2026). |

## What happens

The objectives come from the `m4l2-attrexian_station` block of `global/objectiveslist.txt`
(`RescueChiefEngineer`, `RestorePower`, `ProtectChiefEngineer`). At start the script shows
`RescueChiefEngineer` and `FindDallasCrew`; `FindDallasCrew` is not defined in that block, so it
appears to refer to the objective carried over in name only.

1. **Tram.** `cinematic_intro`: Munro talks with the Enterprise, then rides a tram that bashers
   attack along the way (`intro_basher1`, `intro_basher2`, `tram_origin`).
2. **Gonzales.** The scene hands over to an animated armature scene
   (`cinematicArm_MeetGonzales_Start`) in which Munro meets Gonzales of the Dallas crew; its end
   completes `FindDallasCrew`.
3. **The engineer, locked in.** After a fight outside (`seq1_start`; `seq1_end` runs when its
   three aliens die, `seq1_bulletproof` is a fallback trigger), the engineer gets up behind a
   window, talks to the team and draws a pistol (`SequenceEngineerRescue`). Her door is locked.
4. **Fire jump.** Munro goes up alone through a timed jump section: `SteamJumpPuzzle` switches a
   hurt volume and its effect on and off in a fixed 2 to 4 s cycle (a comment says it was changed
   from steam to fire). Gonzales stays below at the locked room (`gonzales_goaway`).
5. **Opening the door.** The tricorder puzzle `EngineerDoorPuzzle` at (512, -2144, 144) unlocks
   the door, completes `RescueChiefEngineer` and shows `RestorePower`. Walking in plays
   `cinematic_EngineerRescue`, after which she goes with Munro toward the core. If the engineer
   (`Engineer`, health 300, then 200) dies, the mission fails (`EngineerDead`).
6. **Into the core.** `CoreLift_Trigger` lowers the lift to the central core (`CoreLift_MoveDown`),
   a group of two lurkers and a chewer attacks (`stage2`), then `PowerCoreLift_Trigger` lowers the
   power-core lift (`PowerCoreLift_MoveDown`).
7. **Defend the engineer.** The engineer walks to the controls and `ProtectChiefEngineer` is shown.
   Four wave stages follow (`SequenceStartCoreWaveBattlePart1..4`, groups
   `CoreSpawnerGroupOne..Three` plus flying waves). At the end `ProtectChiefEngineer` and
   `RestorePower` complete.
8. **Exit.** `cinematic_end` plays the closing scene; its skip thread changes level to `ent-deck8`
   and sets the mission number to 3.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Gonzales | `char/hazardteam_gonzales-M4.tik` | Dallas Hazard Team member, joins here |
| Engineer | `char/attrexian-m4-secpistol-engineer-f.tik` | The chief engineer; must survive |
| Tuvok, FakePicard, FakeChell, FakeMunro | `char/starfleet_tuvok.tik` and stand-ins at (1084..1204, -3004, 640) | Scene stand-ins |
| `intro_munro` | `char/hazardteam_munro.tik` | Tram-scene stand-in |

## Enemies

Bashers (`char/alien-type1c-basher.tik`) in the tram scene; lurkers and chewers in the fights;
flying waves in the core battle.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script, after `cinematic_end` | Changes level to `ent-deck8` |
| Fail | Engineer killed | `missionfailed` |
| Puzzle | `EngineerDoorPuzzle` at (512, -2144, 144) | Tricorder puzzle |
| Secret | `trigger_secret` at (3664, -3520, -3152) | Reached with `secret_liftButton` (use, at (4032, -3520, -3400)), which sends the power-core lift up or down 960 units (`secret_lift`); the button is enabled when the power-core lift arrives |

## The missing `m4l2a`

There is no `m4l2a-attrexian_station` map, script or `trigger_changelevel` target. The name still
appears in the data:

| Where | What |
|---|---|
| `maps/global_scripts/global_playerLoadout.scr` | A loadout function `globalLoadout_m4l2a_attrexian_station`; no level calls it |
| `global/objectiveslist.txt` | The section comment above the `m4l2-attrexian_station` block names `m4l2a`; the block itself is shared and loaded by `m4l2b` |
| `loc/Eng/dialog/m4l2a-attrexian_station.dlg` | Dialogue list nearly identical to `m4l2b`'s; the two differ only in the spelling of the engineer's name |
| `music/m4l2a-attrexian_station.mus`, `music/m4l2c-attrexian_station.mus` | Music scripts for an `m4l2a` and an `m4l2c` |
| `cams/cam02-m4l2c-son.kfc` | A camera path named for an `m4l2c` |

Nothing changes level to `m4l2a` or `m4l2c`. The second half of mission 4 appears to have been
planned as more than one map and cut down to `m4l2b`.

## ArenaVM status

- `scripts/drives/ef2/m4l2b-attrexian_station.drive` plays the whole level through the real game loop, skipping the
  scenes, with a player who can't die, though the engineer can (25 December 2026).
- **The fire jump.** From the ledge's north-east corner, (189, -3646), jump past the thick pipe on to the pipe end
  at (304, -3712), and on east to the walkway at x 450. A jump from further south meets the thick pipe.
- **Defending the engineer.** Stand right in front of the console, (2700, -3060): chewers that burst near the
  engineer do most of the harm. Ammunition decides it: open with the Attrexian rifle, refill at the console
  (2434, -3104), and change guns when one runs dry. That won 8 tries of 8 with a player who can't die; without
  changing guns it won 7 of 12 (25 December 2026). Stopping at the health console beside it as
  well, (2434, -3040), leaves the engineer alone too long (lost 3 of 3).
- **With a player who can die** that fight was won 4 times in 42, from a save made just before it with the engineer
  nearly unhurt (195 of 200 health; 26 December 2026), and never in a whole play. What did best: the plasma shotgun
  (over twice the harm a second of any other gun), dodging, short bursts, moving between (2700, -3250) and
  (2640, -3060). The engineer usually falls first, nearly all of it to the chewers' shots at 15 each; they are aimed
  there on purpose (`sethatemodifier( 20 )`), and ArenaVM picks targets by the game's own rule. On the way, use bullets
  in the lift's ambush: the shotgun hits the engineer too.
- **Ammunition carried in.** Started by itself, the level leaves some 30 plasma for that fight; a player who comes from
  `m4l1b` carries about 200. With 190 written into a copy of the save, the shotgun and side-steps won 3 of 8. Played on
  from `m4l1b`, four of six reached this level, three of them the fight, and none won it (26 December 2026). Most fall
  with ammunition left, so that isn't all of it. The level's harm is the game's own for Normal (1).
- `--arena-visit-check m4l2b-attrexian_station` (staged, not a play-through) showed
  `RescueChiefEngineer` and stopped at 45 s with 8 triggers left. `cinematic_intro` was waiting on
  an entity (a stand-in's walk or a tram move); the tram scene alone holds about 40 s of waits.
- The 90 s traced script check got further: the tram scene ended at about 55 s and the Gonzales
  armature scene (43 s long) was still playing at 85 s. So the intro appears to run; the visit
  check's 45 s limit is the reason it stopped.
- The check flagged one command aimed at an absent entity.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), `global/objectiveslist.txt`, `global_playerLoadout.scr`, the pak file lists, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
