# Idryll ruins 2c: the scientists and the son (`m5l2c-drull_ruins1`)

| | |
|---|---|
| Part of | Mission 5, Idryll ruins, last map of the route (`m5l1a`, `m5l1b`, `m5l2a`, `m5l2b`, `m5l2a` again, **`m5l2c`**) |
| Reached from | [`m5l2a-drull_ruins1`](m5l2a-drull_ruins1.md), second visit, west exit |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), by script (`cinematicDrullSon_SkipThread`); sets `game.globalMissionEnterprise` to 4 |
| Script | `maps/m5l2c-drull_ruins1.scr`, with `maps/m5/m5l2c_dialog.scr` and the shared `global_*` scripts |
| ArenaVM status | Plays from start to exit (December 2026) with a player who can't die (`scripts/drives/m5l2c-drull_ruins1.drive`). A mortal scripted player gets as far as the bashers and seldom beats both; not played by hand. |

## What happens

The team is back together. `FindScientists` is shown; `DestroyTurrets`, `SealGasVents`,
`DeactivateTripWires` and `ReuniteWithTeam` are shown and completed at start.

1. **Turret chamber.** `turretChamberStart` shows `DisableTurrets`. Chell works a console while
   four turrets (50 health each) keep respawning (`biofactoryTurretSpawnWave`,
   `biofactoryTurretRespawn`) and Kourban and Telsia take positions. Each hit on Chell takes 75
   from a gauge (`chellGauge`); if it empties, the mission fails. When she is done,
   `DisableTurrets` completes and the next door unlocks.
2. **The scientists.** `cinematicDrullFatherAndGirlfriend`: the team finds Doctor Inigor and
   Doctor Kleeya, who say Inigor's son is trapped further down. The scene's end completes
   `FindScientists` and shows `FindIdryllSon`. Munro goes on down; the script places the team at
   the scientists' room.
3. **Down to the son.** A bridge collapses as aliens charge across it and one flies in
   (`bridgeStart`, `bridgeExplode`). `liftDownToSon_Move` lowers a lift 2376 units; lurkers attack
   at the bottom (`sequenceAlienGroup1Attack`) and a turret pair activates.
4. **Bashers.** Entering the boss room (`sequenceBossFight`) locks the door behind; `basher1` charges
   through a door, and `basher2` bursts out of a wall (`basherWallExplode`). When two kills are
   counted (`checkBossKilled`) the door unlocks. A console (`bossBridgeMove`) lowers a bridge.
   The wall `basher2` comes out of has no floor for a second, until the rubble is solid. When it
   spits first instead of charging it drops into the trench below (z -2912), where it can be
   followed by the ladder in the first half of the room. Whether the original's does isn't known.
5. **The son.** `cinematicDrullSon`: Munro finds Krindo and `FindIdryllSon` completes. During the
   scene the final room's platform and walkways break up in explosions (`endExplode`). The scene's
   end changes level to `ent-deck1_bridge` and sets the mission number to 4.

Killing any of the three Idryll fails the mission (`drullKillThread`, reason `CivilianKilled`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell, Kourban, Telsia | `char/hazardteam_*.tik` | Away team |
| Munro | `char/hazardteam_munro.tik` | Scene stand-in |
| Inigor | `char/inigor-noweapon.tik` | Idryll scientist, father; health 200 |
| Kleeya | `char/kleeya-noweapon.tik` | Idryll scientist; health 200 |
| Krindo | `char/krindo-noweapon.tik` | Inigor's son; health 200 |

## Enemies

Turrets, lurkers (`alienGroup1`, `bridgeAlien1..4`, flying launches through `randomAlienLaunch`)
and bashers (`char/alien-type1c-basher.tik`, `basher1` and one from the wall).

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Arrival | `info_player_start` `m5l2a-to-m5l2c` at (-5120, -4304, -184) | The only player start; `m5l2a`'s exit gives no spawn spot |
| Exit | Script, end of `cinematicDrullSon` | To `ent-deck1_bridge` |
| Fail | Chell's gauge empties; an Idryll dies | `missionfailed` |
| Gate | Boss-room door `doorBoss` | Unlocks after two `checkBossKilled` calls |
| Secrets | `trigger_secret` at (-4468, -2520, -2464), (-1768, -488, -2896), (-5220, -2476, 64), (-3936, -2144, -2528) | `gs_sovereign` at (-1776, -488, -2904) and `gs_rom-warbird` at (-3944, -2112, -2552) stand by two of them; `secretWeakDoor1` breaks when shot |

## ArenaVM status

- `--arena-visit-check m5l2c-drull_ruins1` (staged, not a play-through) started the turret
  chamber at 0.1 s and showed `DisableTurrets`, then walked into the scientists' scene trigger at
  7 s, before the turret sequence was done. It stopped at 52 s with 23 triggers left and 15
  threads waiting (`turretChamberStart` itself, alien launches and damage watchers).
  `DisableTurrets` was not completed. The check jumps to triggers, so it does not respect the
  locked door between the chamber and the scientists.
- In ArenaVM the map can only be loaded directly: reaching it needs `m5l2a`'s second visit, which
  depends on a `game.*` variable that ArenaVM does not carry between levels.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
