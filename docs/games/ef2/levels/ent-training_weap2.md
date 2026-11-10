# Holodeck weapon training 2: grenade launcher (`ent-training_weap2`)

| | |
|---|---|
| Part of | Enterprise visit IGM4 (after mission 5), holodeck exercise 2 of 4 |
| Reached from | `ent-deck8`: taking the grenade launcher from the holodeck weapon stand (`maps/igm4/holodeck_IGM4.scr`) |
| Leads to | `ent-deck1_bridge`, through the script thread `IGM4IsOver` |
| Script | `maps/ent-training_weap2.scr` |
| ArenaVM status | Ends: killing the six enemies runs the group death thread and the level changes to `ent-deck1_bridge` (fight check, November 2026). Not hand-tested. |

## How the player gets here

Visit IGM4 follows mission 5: `m5l2c-drull_ruins1.scr` sets `game.globalMissionEnterprise` to 4
and sends the player to `ent-deck1_bridge` (the IGM3 deck 7a script also sets 4 as it sends the
player to `m5l1a-drull_ruins1`). On deck 8, `maps/igm4/ent-deck8-mission4.scr` points
`triggerHoloDeck` at `startHoloTrainingMissionIGM4`. Touching the grenade launcher on the stand
(`grenadeLauncherGo`) gives it, locks the holodeck door, starts a conversation with Korban, and
changes level to `ent-training_weap2`.

## What happens

1. The holodeck grid shows around the player, AI is off, and objectives are loaded from `IGM4`
   (or `IGM4alt` when `game.IGM4GoToTelsia` is set), so the visit's objectives carry over.
2. The grid fades out and AI starts. Six mercenaries (`enemy1`..`enemy6`) are put in group 123
   with `IGM4IsOver` as the group's death thread.
3. `givePlayerAmmo` keeps plasma and Federation ammunition at 200.
4. **End.** When the last enemy dies, `IGM4IsOver` brings the grid back, takes the grenade
   launcher, sets health to 100 and completes `IGM4HoloDeck`. Korban and Picard are spawned hidden
   just to speak: Korban comments on the result, Picard calls Munro to the bridge, and Munro
   answers. The script then sets `game.checkEntMission4RoomsVisited` to 10 and
   `game.globalMissionEnterprise` to 5, and changes level to `ent-deck1_bridge`.

Unlike the other three, this exercise doesn't return to deck 8; it moves the story on to the next
bridge scene. The old ending in `holodeck_IGM4.scr` (`holoMissionIGM4Over`, and a level change to
`m6-deck1_bridge`) is commented out.

## Enemies

| Name | Class | TIKI |
|---|---|---|
| `enemy1`, `enemy4`, `enemy5` | `char_merc_hostile_shotgun_human-male1` | `char/human-m9-merc-shotgun-m1.tik` |
| `enemy2` | `char_merc_hostile_grenade_andorian-male2` | `char/andorian-m9-merc-grenade-m2.tik` |
| `enemy3` | `char_merc_neutral_grenade_andorian-male2` | `char/andorian-m9-merc-grenade-m3.tik` |
| `enemy6` | `char_merc_hostile_grenade_andorian-male3` | `char/andorian-m9-merc-grenade-m3.tik` |

`enemy3`'s class is a neutral one, unlike the rest. It is still in group 123, so it has to die for
the level to end; whether it fights back was not checked.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Group death thread `IGM4IsOver` | Spawns a `trigger_changelevel` to `ent-deck1_bridge` (no spawn spot) |
| Lift | `lift01_Trigger` at (4728, 352, 80) moves `lift01` | As in [`ent-training_weap1`](ent-training_weap1.md) |
| Fall catchers | Two `trigger_teleport` named `teleportTrigger` | Removed when the exercise ends |
| Secrets | None | |

## ArenaVM status

- `--arena-fight-check ent-training_weap2` (November 2026, after `setgroupid` and `groupdeaththread` were implemented) killed all six and the level changed to `ent-deck1_bridge` at 22 s. The bullets below are from before.
- **The level can't end in ArenaVM as it stands.** `groupdeaththread` is accepted but only
  counted as deferred, and `setgroupid` is left for a later phase
  (`src/arena/script/world.rs`), so killing every enemy does not run `IGM4IsOver`. Found by reading
  ArenaVM's source, not by a run.
- `--arena-visit-check ent-training_weap2` (a staged check, not a play-through) walks into one
  trigger and stops at 50 seconds with one trigger left and `givePlayerAmmo` waiting (an endless
  loop by design). The level is waiting for the enemies to die; the check doesn't fight.
- `--arena-fight-check ent-training_weap2` fired no shots and killed none; why was not looked
  into.
- Korban's and Picard's lines at the end come from hidden characters spawned at the origin; not
  checked.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the
Enterprise scripts that lead to it, and the objective and dialogue text under `loc/eng/`. No
dialogue or script bodies are copied here.
