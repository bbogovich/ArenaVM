# Holodeck weapon training 3: photon burst (`ent-training_weap3`)

| | |
|---|---|
| Part of | Enterprise visit IGM6 (after mission 8), holodeck exercise 3 of 4 |
| Reached from | `ent-deck8`: taking the photon burst from the holodeck weapon stand (`maps/igm6/holodeck_IGM6.scr`) |
| Leads to | `ent-deck8`, at `spawnSpotHoloDeck`, through the script thread `IGM6IsOver` |
| Script | `maps/ent-training_weap3.scr` |
| ArenaVM status | Plays from its start back to the ship within visit 6's route, with a player who can't die (25 December 2026; routes in [ENTERPRISE.md](../ENTERPRISE.md#arenavm-status)). |

## How the player gets here

Visit IGM6 follows mission 8: `m8l1b-drull_ruins2.scr` and `m8l2b-drull_ruins2.scr` set
`game.globalMissionEnterprise` to 6 as they send the player to `ent-deck8`. On deck 8,
`maps/igm6/ent-deck8-mission6.scr` points `triggerHoloDeck` at `startHoloTrainingMissionIGM6`.
Touching the photon burst on the stand (`photonBurstGoIGM6`) gives it and changes level to
`ent-training_weap3`. Unlike the other three, this one doesn't lock the holodeck door first.

## What happens

1. The holodeck grid shows around the player, AI is off, and objectives are loaded from `IGM6`,
   so the visit's objectives carry over.
2. The grid fades out and AI starts. Six mercenaries (`enemy1`..`enemy6`) are put in group 123
   with `IGM6IsOver` as the group's death thread.
3. `givePlayerAmmo` keeps plasma and Federation ammunition at 200.
4. **End.** When the last enemy dies, `IGM6IsOver` brings the grid back, fades out, sets
   `game.IGM6CompleteHoloMission` to 2 and `game.checkEntMission6RoomsVisited` to 5, and changes
   level to `ent-deck8` at `spawnSpotHoloDeck`.

Back on deck 8, the mission-6 script sees the room count of 5 and runs `holoMissionIGM6Over`:
it takes the photon burst back, sets health to 100, raises the room count to 6 and sets
`game.IGM6MeetInBriefingRoom`.

## Enemies

| Name | Class | TIKI |
|---|---|---|
| `enemy1` | `char_merc_hostile_photon_andorian-male3` | `char/andorian-m9-merc-rocket-m3.tik` |
| `enemy4` | `char_merc_hostile_photon_andorian-male2` | `char/andorian-m9-merc-rocket-m2.tik` |
| `enemy5` | `char_merc_hostile_photon_andorian-male1` | `char/andorian-m9-merc-rocket-m1.tik` |
| `enemy2` | `char_merc_hostile_disruptor_klingon-male1` | `char/klingon-m9-merc-disruptor-m1.tik` |
| `enemy6` | `char_merc_hostile_disruptor_klingon-male2` | `char/klingon-m9-merc-disruptor-m2.tik` |
| `enemy3` | `char_merc_hostile_disruptor_klingon-male3` | `char/klingon-m9-merc-disruptor-m3.tik` |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Group death thread `IGM6IsOver` | Spawns a `trigger_changelevel` to `ent-deck8` with spawn spot `spawnSpotHoloDeck` |
| Lift | `lift01_Trigger` at (4728, 352, 80) moves `lift01` | As in [`ent-training_weap1`](ent-training_weap1.md) |
| Fall catchers | Two `trigger_teleport` named `teleportTrigger` | Removed when the exercise ends |
| Leftover | The objective refresh can point `triggerHoloDeck` at `barclayCallsMunroToShuttleBayIGM6` | Copied from the deck 8 script; neither the entity nor the thread is in this level |
| Secrets | None | |

## ArenaVM status

- `--arena-fight-check ent-training_weap3` (November 2026, after `setgroupid` and `groupdeaththread` were implemented) killed all six and the level changed to `ent-deck8$spawnSpotHoloDeck` at 16 s. The bullets below are from before.
- **The level can't end in ArenaVM as it stands.** `groupdeaththread` is accepted but only
  counted as deferred, and `setgroupid` is left for a later phase
  (`src/arena/script/world.rs`), so killing every enemy does not run `IGM6IsOver`. Found by reading
  ArenaVM's source, not by a run.
- `--arena-visit-check ent-training_weap3` (a staged check, not a play-through) walks into one
  trigger and stops at 50 seconds with one trigger left and `givePlayerAmmo` waiting (an endless
  loop by design). The level is waiting for the enemies to die; the check doesn't fight.
- `--arena-script-check`: the standing player took 2778 damage over 90 seconds, so the enemies
  attack. Their shots are instant lines whatever the weapon, so the photon and disruptor
  mercenaries don't fire projectiles (see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).
- `--arena-fight-check ent-training_weap3` fired 3 shots, 3 hits, and killed 1 of the 6.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the deck 8
scripts that lead to it, and the objective text under `loc/eng/`. No dialogue or script bodies are
copied here.
