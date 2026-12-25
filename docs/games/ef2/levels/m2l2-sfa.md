# Holodeck exercise: Klingon facility (`m2l2-sfa`)

| | |
|---|---|
| Part of | Mission 2 (Starfleet Academy), level 3 of 3. See [Mission 2](mission-02.md) |
| Reached from | [`m2l1-sfa`](m2l1-sfa.md), after the Telsia scene |
| Leads to | [`ent-deck8`](ent-deck8.md), after the closing scene with Picard. Sets `game.globalMissionEnterprise` to 1 |
| Script | `maps/m2l2-sfa.scr`, with global scripts for spawn waves, tricorder route puzzles and moving lifts |
| ArenaVM status | Driven in the real loop to the barracks junction panel (`scripts/drives/ef2/m2l2-sfa.drive`, November 2026); the player doesn't survive the barracks wave yet. |

## What happens

The level opens with a caption saying years have passed (`$$YearsLater$$`). Munro and Korban, a
Klingon, ride a lift down into a Klingon facility under Romulan attack, and the objective
`EscapeFacility` is shown. The objective marker sits on a bat'leth on display in the great hall
(`weaponBatleth`). The facility is a holodeck simulation: at the end the computer announces that
the simulation is over and the Academy holodeck fades in around the player. The script
suggests this is one of Munro's training exercises at the Academy.

Distant explosions shake the screen and drop dust every 15 to 30 seconds until the simulation
ends (`commonAmbientExplosions`). Korban fights alongside the player and opens locked doors at
wall panels (`commonKorbanUsePanel`).

The route that the script and the map's triggers actually run:

1. **Lift and first hallway.** The lift (`lift1_Cab`) descends 1360 units. The first group of
   Romulans (`romulan3_*`, group 30) attacks; when it falls, Korban works a door panel and a
   second wave beams in from four spawners (`spawnHallway2_Romulan1..4`).
2. **The barracks door.** When the second wave is dead Korban finds the barracks door broken:
   objective `RepairDoorBarracks`. He opens a ceiling vent instead (`seqHallway2_FoundVent`).
3. **Vent shaft with flame jets.** Inside the vent three flame jets cycle on and off
   (`seqVentShaft1_FirePuzzle1..3`); each has a `trigger_hurt` that is live only while its jet
   burns. The vent behind the player closes, and the far end opens into the barracks. An autosave
   is made at the start.
4. **Barracks junction panel.** A `puzzle_object` at (3198, 720, 160) needs the tricorder and runs
   a route puzzle (`globalTricorderRouteData_Medium1`). Solving it completes `RepairDoorBarracks`,
   unlocks `doorLocked2`, and starts a spawn wave from 11 spawners (`spawnBarracks1_*`).
5. **Lift to the great hall.** When that wave is dead, a trigger (`triggerSeqBarracks1_Wave1`) raises a second lift with four
   Romulans (`romulan5_*`) charging off it. When they are dead, a trigger at the lift sends Korban to its
   panel (`seqTactical_Lift2CallKorban`); once the player is beside him the lift descends 1376
   units. Two more Romulans (`romulan10_*`, group
   100) wait in the hallway; their deaths, or the trigger at (1868, 1750, -1079), send Korban to
   unlock the great hall door.
6. **Great hall.** Entering the hall (`seqGreatHall_Showdown`) closes and locks the door behind the
   player, swaps the player to a bat'leth (taken from a display model, `weaponBatleth`), arms
   Korban with one too, and starts a spawn wave from 28 spawners (`spawnGreatHall1..28`, rifles
   and pistols at random, with charge triggers that send them at the player). When the whole wave
   is dead `commonEndLevel` runs.
7. **End of the simulation.** The player's weapons are taken, `EscapeFacility` completes, the
   holodeck model fades in, and the player and Korban are warped onto the Academy holodeck
   (`nodePlayer_HolodeckCenter`), with control returned.
8. **Picard.** Walking toward the holodeck exit fires a `trigger_once` at (-160, 4208, 1112):
   `cinematicArm_MeetPicard_Start` plays the armature cinematic `cins/m2l3-picard.cin`, in which
   Picard and Stemmons meet Munro. Its end thread changes level to `ent-deck8`.

### Sections the script defines but never runs

The script also has threads for an entrance fight, a basement, a third hallway, a second vent
shaft with two flame jets, and a tactical room with a second junction panel and an objective
`RepairDoorTactical`. Nothing calls them: no trigger in the map names them and no other thread
starts them. They appear to be cut content. The same goes for a cafeteria scene with Chell
(`cinematicArm_MeetChell`, `cins/m2l3-chell.cin`): it is created but its start is commented out.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Korban | `char/hazardteam_kourban-m2.tik` | Teammate for the whole simulation |
| Romulan rebels | `char/romulan-m2-rebel-rifle-*.tik`, `char/romulan-m2-rebel-pistol-*.tik` | Enemies: 12 placed, the rest beamed in by spawners |
| Picard | `char/starfleet_picard.tik` | Closing scene |
| Stemmons | `char/starfleet_functionary.tik` | Closing scene |
| Munro | `char/hazardteam_sf-munro.tik` | Placed for the closing scene; the player model is set to `models/char/munro_sf.tik` |

The loadout (`globalLoadout_AssignWeapons("m2l2_sfa")`) gives the Starfleet phaser and tricorder,
the burst rifle and the compression rifle, and the level brings the compression rifle up first.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematicArm_MeetPicard_ArmEnd` | Spawns `trigger_endlevel` with map `ent-deck8` and sets `game.globalMissionEnterprise` to 1 |
| `m2l3-sfa` | `commonEndLevel`, commented out | See below. Not reachable |
| Great hall door | `doorLocked5` | Locks behind the player for the final fight |
| Health | `enviro_klingon_health-console` at (3029, 1600, 287) | A health terminal |

No `trigger_secret` or golden starship collectible in the entity lump.

### The `m2l3-sfa` reference

The only mention of a map named `m2l3-sfa` is a commented-out level change at the end of
`commonEndLevel`. No `m2l3-sfa.bsp` exists in any of the game's pak files, no map entity names it,
and no other script changes level to it. The path is not reachable.

The data suggests a separate Academy level after the simulation was planned and then folded into
the end of this one. This level uses `m2l3` names for its closing scene (`cins/m2l3-picard.cin`,
cameras `m2l3_picard_shot1/2`), and several `m2l3` files are present but loaded by nothing:

| Leftover | What it is |
|---|---|
| `maps/m2/m2l3_dialog.scr` | +use dialogue for Picard, Stemmons, Chell and Academy staff; no script includes it |
| `globalLoadout_m2l3_sfa` in `global_playerLoadout.scr` | A loadout no level asks for |
| `music/m2l3-sfa.mus`, `loc/Eng/dialog/m2l3-sfa.dlg` | Music and dialogue text for the missing map |

## ArenaVM status

- November 2026, real game loop, no god mode (`ARENAVM_AIM=1
  ARENAVM_DRIVE=@scripts/drives/ef2/m2l2-sfa.drive`, entered from `m2l1-sfa` or with `--map`): played
  to `ent-deck8`. The lift down, the hallway fights, Korban's vent and the flame-jet shaft, the
  barracks junction panel, then its spawn wave, which is four waves of one to three
  (`globalSpawnWave_Setup("spawnBarracks1_", 11, 4, 1, 3, 10)`), each beaming in only when the
  last is dead, so the route hunts through the barracks and climbs the stairs on its west side
  (about (3200, 1650)) to the upper floor. The wave's death makes `triggerSeqBarracks1_Wave1`
  live; the second lift rises with four Romulans, Korban rides it down with the player, the two
  Romulans below die and he opens the great hall. There the player takes up the bat'leth but the
  route uses the burst rifle; four waves of two to four (28 spawners, nodes 60 and 61) fall to
  Korban and the player, `commonEndLevel` runs, the holodeck fades in, and walking to the exit
  starts Picard's scene, skipped, which changes level to `ent-deck8` at 454 s of play;
  the player ended on 100 health.
- What it took: enemies firing at the data's rate (fix package 11); the drive's `fire` pulling the
  trigger only with an enemy in sight, so the level's 150 plasma lasts (the burst rifle ran dry in
  the first fights before); the stairs found with `--arena-floor-map`, as the path nodes route a
  character up a 100-unit wall at (3580, 1780). Earlier the "eleven-strong wave" looked like a
  stall: one Romulan of the first wave holding a cover node out of sight keeps the next waves
  from coming, which `ARENAVM_TRACE_PRINT` and the deaths showed.
- `--arena-visit-check m2l2-sfa` (a staged check that moves the player trigger to trigger, not a
  play-through, and not in story order) stopped at 58 s with 5 triggers left and 3 threads waiting:
  `seqGreatHall_Showdown`, which appears to be waiting for Korban to come within 192 units of the
  player before the final wave starts; `commonAmbientExplosions`, which loops until the simulation
  ends; and `sparksBlownPanels`. `EscapeFacility` was shown. The check walked into the Picard
  trigger at 11 s, out of order, and no level change followed before it stopped.
- `--arena-script-check` with `ARENAVM_TRACE` (90 s, player standing): Korban and the first
  Romulans are placed and move between `CORE/HOLD` and `CORE/WANDER_WAIT` states; 11 commands are
  aimed at absent entities.
- The barracks junction panel is a tricorder route puzzle; ArenaVM solves it by holding use for
  its set time rather than running the minigame ([ARENAVM.md](../../../../ARENAVM.md#known-gaps)).

## Sources

Read from the player's own data at run time: the map's entities, the level script and its
includes, the `.cin` files, the pak file listings, and the dialogue text under `loc/eng/`. No
dialogue or script bodies are copied here.
