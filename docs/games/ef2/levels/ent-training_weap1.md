# Holodeck weapon training 1: field assault rifle (`ent-training_weap1`)

| | |
|---|---|
| Part of | Enterprise visit IGM1 (after mission 2), holodeck exercise 1 of 4 |
| Reached from | `ent-deck8`: taking the field assault rifle from the holodeck weapon stand (`maps/igm1/holodeck_IGM1.scr`) |
| Leads to | `ent-deck8`, at `spawnSpotHoloDeck`, through the script thread `IGM1IsOver` |
| Script | `maps/ent-training_weap1.scr` |
| ArenaVM status | Ends: killing the six enemies runs the group death thread and the level changes to `ent-deck8` at `spawnSpotHoloDeck` (fight check, November 2026). Not hand-tested. |

## How the player gets here

The first Enterprise visit (IGM1) follows mission 2: `m2l2-sfa.scr` sets
`game.globalMissionEnterprise` to 1 and the deck scripts then run their mission-1 setup. On deck 8,
`maps/igm1/ent-deck8-mission1.scr` points `triggerHoloDeck` at `startHoloTrainingMissionIGM1`.
Touching the rifle on the holodeck stand (`fieldAssaultRifleGo`) gives the field assault rifle,
locks the holodeck door and changes level to `ent-training_weap1`.

## What happens

1. The holodeck grid shows around the player, AI is off, and objectives are loaded from `IGM1`,
   showing the Enterprise visit's own objectives so the list carries over. Weapons are not given
   here; the rifle comes from the stand.
2. The grid fades out and AI starts. Six mercenaries (`enemy1`..`enemy6`) are put in group 123
   with `IGM1IsOver` as the group's death thread, and their wander tendency is set to 0.
3. `givePlayerAmmo` sets plasma and Federation ammunition to 200 every second for the rest of the
   level.
4. **End.** When the last of the six dies, `IGM1IsOver` brings the grid back around the player,
   fades out, sets `game.holoDeckMissionIGM1Done` to 1 and changes level to `ent-deck8` at
   `spawnSpotHoloDeck`.

Back on deck 8, the mission-1 script sees `holoDeckMissionIGM1Done` and runs
`holoMissionIGM1Over`: it takes the rifle back, sets health to 100, completes `IGM1HoloDeck` and
counts the holodeck as one of the rooms visited on this stop.

## Enemies

| Name | Class | TIKI |
|---|---|---|
| `enemy1` | `char_merc_hostile_shotgun_human-male1` | `char/human-m9-merc-shotgun-m1.tik` |
| `enemy2`, `enemy3` | `char_merc_hostile_pistol_human-female1` | `char/human-m9-merc-pistol-f1.tik` |
| `enemy4`, `enemy6` | `char_merc_hostile_shotgun_human-male2` | `char/human-m9-merc-shotgun-m2.tik` |
| `enemy5` | `char_merc_hostile_pistol_human-female2` | `char/human-m9-merc-pistol-f2.tik` |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Group death thread `IGM1IsOver` | Spawns a `trigger_changelevel` to `ent-deck8` with spawn spot `spawnSpotHoloDeck` |
| Lift | `lift01_Trigger` (`trigger_multiple`) at (4728, 352, 80) moves `lift01` | Held and disabled when the exercise ends |
| Fall catchers | Two `trigger_teleport` named `teleportTrigger`, at (3248, 644, 180) and (4512, -148, 180) | Removed when the exercise ends |
| Secrets | None | |

The four weapon-training maps share this layout: the same start (3624, -1296, 320), lift and
teleporters.

## ArenaVM status

- November 2026: played from deck 8 within the whole visit 1 drive, chained from m2l2; the
  return lands on deck 8 as it was left, at `spawnSpotHoloDeck` (see [deck 8](ent-deck8.md)).
- November 2026, real game loop, no god mode: the lesson part of
  `scripts/drives/ef2/ent-deck8-visit1.drive`, run from `--map ent-training_weap1` with the rifle
  given (`ARENAVM_GIVE`), plays the lesson to its end and back to deck 8, where `igm1holodeck`
  completes (73 s). The whole visit drive started with `--map ent-deck8` sat in the arrival scene
  for 20 minutes without a step: it needs the visit's game variables from m2l2's end. Each mercenary has its own combat nodes (`setnodeid` 101 to 106 on the
  characters, `nodeid` on the helper nodes); the shotgun mercenaries close in once `groupattack`
  tells their group 123 of the player, and the route walks to the pistol mercenaries' posts
  (`enemy2` at the west balcony, `enemy3` down the ramp, `enemy5` across the lower floor) with the
  aiming hook. The bullet below about the other five staying out of sight is from before.
- November 2026, real game loop from deck 8 (`scripts/drives/ef2/ent-deck8-visit1.drive`): the
  lesson loads with the rifle and the visit's objectives. `level_ai(0)` was ignored, so the six
  mercenaries opened fire from the first frame, about 20 shots a second between them, and a
  player standing at the start died in about 4 s. It now holds every character's AI until
  `level_ai(1)` at the end of the grid's fade (4.6 s). Fighting from the start with the aiming
  hook kills the nearest mercenary; the other five stay out of sight, so a route that hunts
  them is still to be written, and the trip back to deck 8 has not been driven.
- `--arena-fight-check ent-training_weap1` (November 2026, after `setgroupid` and `groupdeaththread` were implemented) killed all six and the level changed to `ent-deck8$spawnSpotHoloDeck` at 16 s. The bullets below are from before.
- **The level can't end in ArenaVM as it stands.** `groupdeaththread` is accepted but only
  counted as deferred, and `setgroupid` is left for a later phase
  (`src/arena/script/world.rs`), so killing every enemy does not run `IGM1IsOver`. Found by reading
  ArenaVM's source, not by a run.
- `--arena-visit-check ent-training_weap1` (a staged check, not a play-through) walks into one
  trigger and stops at 50 seconds with one trigger left and one thread waiting, `givePlayerAmmo`,
  which loops for ever by design. The level is waiting for the six enemies to die; the check
  doesn't fight.
- `--arena-script-check`: the standing player took 3548 damage over 90 seconds, so the enemies
  find and shoot the player.
- `--arena-fight-check ent-training_weap1` fired 3 shots, 3 hits, and killed 1 of the 6.
- Not hand-tested on 0.8.4; the trip from deck 8 and back has not been run.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the deck 8
scripts that lead to it, and the objective text under `loc/eng/`. No dialogue or script bodies are
copied here.
