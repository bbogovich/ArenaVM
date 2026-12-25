# Holodeck weapon training 4: tetryon gatling gun (`ent-training_weap4`)

| | |
|---|---|
| Part of | Enterprise visit IGM7 (after mission 9), holodeck exercise 4 of 4 |
| Reached from | `ent-deck8`: taking the tetryon gatling gun from the holodeck weapon stand (`maps/igm7/holodeck_IGM7.scr`) |
| Leads to | `ent-deck8`, at `spawnSpotHoloDeck`, through the script thread `IGM7IsOver` |
| Script | `maps/ent-training_weap4.scr` |
| ArenaVM status | Plays from its start back to the ship within visit 7's route, with a player who can't die (25 December 2026; routes in [ENTERPRISE.md](../ENTERPRISE.md#arenavm-status)). |

## How the player gets here

Visit IGM7 follows mission 9: `m9l2-klingon_base.scr` sets `game.globalMissionEnterprise` to 7 as
it sends the player to `ent-deck1_bridge` (the IGM6 deck 7b script also sets 7 as it sends the
player to `m9l1a-klingon_base`). On deck 8, `maps/igm7/ent-deck8-mission7.scr` points
`triggerHoloDeck` at `startHoloTrainingMissionIGM7`. Touching the gun on the stand
(`tetryonGatlingGunGoIGM7`) gives it, locks the holodeck door and changes level to
`ent-training_weap4`.

## What happens

1. The holodeck grid shows around the player, AI is off, and objectives are loaded from `IGM7`,
   so the visit's objectives carry over.
2. The grid fades out and AI starts. Nine mercenaries (`enemy1`..`enemy9`) are put in group 123
   with `IGM7IsOver` as the group's death thread: the largest group of the four exercises.
3. `givePlayerAmmo` keeps plasma and Federation ammunition at 200.
4. **End.** When the last enemy dies, `IGM7IsOver` brings the grid back, fades out, sets
   `game.IGM7HoloDeck` to 2 and `game.checkEntMission7RoomsVisited` to 3, and changes level to
   `ent-deck8` at `spawnSpotHoloDeck`.

Back on deck 8, the mission-7 script sees the room count of 3 and runs `holoMissionIGM7Over`:
it takes the gun back, sets health to 100, shows the go-to-briefing-room objective and enables
the deck's exit trigger.

## Enemies

| Name | Class | TIKI |
|---|---|---|
| `enemy1`, `enemy4`, `enemy5` | `char_merc_hostile_shotgun_human-male1` | `char/human-training-shotgun-m1.tik` |
| `enemy2` | `char_merc_hostile_grenade_andorian-male2` | `char/andorian-m9-merc-grenade-m2.tik` |
| `enemy6` | `char_merc_hostile_grenade_andorian-male3` | `char/andorian-m9-merc-grenade-m3.tik` |
| `enemy3` | `char_merc_hostile_photon_andorian-male2` | `char/andorian-m9-merc-rocket-m2.tik` |
| `enemy7`, `enemy9` | `char_merc_hostile_batleth_klingon-female1` | `char/klingon-m9-merc-batleth-f1.tik` |
| `enemy8` | `char_merc_hostile_disruptor_klingon-male1` | `char/klingon-m9-merc-disruptor-m1.tik` |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Group death thread `IGM7IsOver` | Spawns a `trigger_changelevel` to `ent-deck8` with spawn spot `spawnSpotHoloDeck` |
| Lift | `lift01_Trigger` at (4728, 352, 80) moves `lift01` | As in [`ent-training_weap1`](ent-training_weap1.md) |
| Fall catchers | Two `trigger_teleport` named `teleportTrigger` | Removed when the exercise ends |
| Secrets | None | |

## ArenaVM status

- `--arena-fight-check ent-training_weap4` (November 2026, after `setgroupid` and `groupdeaththread` were implemented) killed all nine and the level changed to `ent-deck8$spawnSpotHoloDeck` at 21 s. The bullets below are from before.
- **The level can't end in ArenaVM as it stands.** `groupdeaththread` is accepted but only
  counted as deferred, and `setgroupid` is left for a later phase
  (`src/arena/script/world.rs`), so killing every enemy does not run `IGM7IsOver`. Found by reading
  ArenaVM's source, not by a run.
- `--arena-visit-check ent-training_weap4` (a staged check, not a play-through) walks into one
  trigger and stops at 50 seconds with one trigger left and `givePlayerAmmo` waiting (an endless
  loop by design). The level is waiting for the enemies to die; the check doesn't fight.
- `--arena-fight-check ent-training_weap4` fired 6 shots, 6 hits, and killed 2 of the 9.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the
Enterprise scripts that lead to it, and the objective text under `loc/eng/`. No dialogue or script
bodies are copied here.
