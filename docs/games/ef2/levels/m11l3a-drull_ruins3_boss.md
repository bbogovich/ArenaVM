# Drull Ruins 3, the lower caves (`m11l3a-drull_ruins3_boss`)

| | |
|---|---|
| Part of | [Mission 11](mission-11.md), level 3 of 4 |
| Reached from | [`m11l2a-drull_ruins3`](m11l2a-drull_ruins3.md), by the final lift |
| Leads to | [`m11l3b-drull_ruins3_boss`](m11l3b-drull_ruins3_boss.md), through a `trigger_changelevel` at (1152, 8608, -128) behind `finalDoor` |
| Script | `maps/m11l3a-drull_ruins3_boss.scr`, with `maps/m11/m11l3a_dialog.scr`, `m11_groupSpawn.scr`, `m11_beamInAmmo.scr` and the global scripts |
| ArenaVM status | Plays through from start to exit by a recorded route, with a player who can die (11 of 19 plays, 26 and 27 December 2026). |

## What happens

The lift from `m11l2a` arrives (`lowerLift`, 776 units down) in lava caves, still shaking. The
enemies here are aliens, not Romulans. Objective `StopCommander` stays shown.

1. A rock platform (`rockPlat1`) bobs in the lava. A first predator (`firstPredator`, health 700)
   wakes at a trigger; its death thread `raiseRockPlat1` changes how the platform moves.
2. `quadSequence` wakes an elite quadruped (`quad`) among steam vents that hurt. When it is down to
   a fifth of its health, a push trigger fires, debris falls and a second one (`quad0`) lands and
   joins in.
3. A falling rock (`dropPredatorRock1`) crashes down ahead.
4. Door 1 is a tricorder `puzzle_object` (5 s) at (-2488, 10624, -296). Solving it runs
   `activatePanel2`: door 1 opens, and door 2 gets its own tricorder puzzle (`door2PuzzleObject`,
   5 s). A predator waits behind each door (`door1_alien1`, `door2_alien1`, health 600 each);
   when both are dead, an autosave trigger is armed.
5. Past door 2, one trigger closes the door behind the player (`door2Close`) and another wakes the
   alien commander (`commanderSequence`). Turrets spawn out of sight (`turretSpawner1/2`) and
   respawn in pairs while the commander lives.
6. The commander's death (`commanderDeath`) arms `finalDoor`, which opens door `t1`, and raises a
   platform (`commanderFulcrum1`). The `trigger_changelevel` lies beyond.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Alien commander | `char/alien-type5-commander.tik` (`commander`) | Boss of this level; its death opens the exit |
| Predators | `char/alien-type4-predator.tik` (`firstPredator`, `door1_alien1`, `door2_alien1`) | Enemies |
| Elite quadrupeds | `char/alien-type3-quad-elite.tik` (`quad`, `quad0`) | Enemies |
| Turrets | `char/alien-type2b-cruiser-turret.tik` | Three placed, more spawned during the commander fight |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` at (1152, 8608, -128) | Behind door `t1`, which `finalDoor` (a `trigger_multiple`, not triggerable at first) opens after the commander dies |
| `trigger_exit` | (1152, 9008, -96) | Marks the exit |
| Door puzzles | `puzzle_object` at (-2488, 10624, -296), then `door2PuzzleObject` | Tricorder, 5 s each |
| Secrets | Three `trigger_secret` | Each beside a golden starship |
| Golden starships | `secret_goldenstarship_sovereign`, `_rom-warbird`, `_nebula` | Collectibles. A structural-integrity rock (`secretRock0`) stands near the `nebula` one and a breakable (`secretRemove`) near the `sovereign` one |
| Ammunition | `beamInFedAmmo` triggers | Federation ammunition beams in |

## ArenaVM status

- `scripts/drives/ef2/m11l3a-drull_ruins3_boss.drive` plays the whole level through the real game loop, with a player
  who can die: both predator doors, the lava lake, the two quadrupeds, the commander and the final door. It
  reached `m11l3b` in 11 plays of 19 (26 and 27 December 2026); most of the rest died to the commander.
- **The way over the lava.** The first predator's death raises `rockPlat1`. Take a run-up on to it, and leap off it
  to the west, about (-1275, 16310): the shore's near edge is too steep to walk.
- **The steam vents** at y 12600 (`quadHurtTrigger`, up to 100 damage a hit) go only when both quadrupeds are dead.
  They stayed until December 2026: the quadrupeds change group at the start of the fight, and ArenaVM ran the
  old group's death thread.
- The commander has 2,500 health. All the Idryll ammunition the route picks up takes about half of it; the route
  finishes with the phaser. The two turrets come back in pairs for as long as the commander lives, where
  the player can't see them come. Until 26 December 2026 up to six came at once: ArenaVM set off a whole chain of spawners.
- Tricorder puzzles are held-use stand-ins.
- **Staying alive.** Heal at the consoles near the start, (-961, 18216), and before the commander, (-897, 9850). Fight
  the quadrupeds from the end of the rocks at (-2368, 14450): their blows reach over 300 units.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
