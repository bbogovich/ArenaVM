# Enterprise visit selector (`ent-deck`)

| | |
|---|---|
| Part of | Developer tool for the Enterprise visits; see [ENTERPRISE.md](../ENTERPRISE.md) |
| Reached from | Nothing in the game: no script or menu loads it. Only by loading the map directly |
| Leads to | [`ent-deck8`](ent-deck8.md) (visits 1, 3, 6, 8), [`ent-deck1_bridge`](ent-deck1_bridge.md) (visits 2, 4, 7), `m7l3-attrexian_colony` (visit 5, a map that does not exist) |
| Script | `maps/ent-deck.scr` |
| ArenaVM status | Loads and runs; shooting a visit's sign loads that visit, which is how the routes of visits 3 to 8 start (25 December 2026; routes in [ENTERPRISE.md](../ENTERPRISE.md#arenavm-status)). |

A tiny test room with eight panels, not part of the game's story. It appears to be a developer
shortcut for starting any of the eight between-mission visits. Its script header is a copy of the
deck 7a one, which names the wrong level.

## What happens

The player is given a phaser and a tricorder and holds the phaser. Eight brush panels
(`script_object` `IGM1` to `IGM8`) stand in two rows of four along one wall, at x = 182. Each panel
waits for damage (`onToMission<N>Wait`). Shooting panel N:

1. sets `game.globalMissionEnterprise` to N,
2. takes the phaser away,
3. spawns a `trigger_changelevel` and fires it.

| Panel | Origin | Goes to |
|---|---|---|
| IGM1 | (182, 104, 136) | `ent-deck8` |
| IGM2 | (182, 32, 136) | `ent-deck1_bridge` |
| IGM3 | (182, -40, 136) | `ent-deck8` |
| IGM4 | (182, -112, 136) | `ent-deck1_bridge` |
| IGM5 | (182, 104, 64) | `m7l3-attrexian_colony`, which does not exist |
| IGM6 | (182, 32, 64) | `ent-deck8` |
| IGM7 | (182, -40, 64) | `ent-deck1_bridge` |
| IGM8 | (182, -112, 64) | `ent-deck8` |

The decks match where each visit really starts. The IGM5 target suggests that visit 5 was once meant
to lead into mission 7 (the Attrexian colony); in the shipped game missions 6 to 8 run back to back
and every visit 5 script is empty. The step counters are not reset, so a visit started this way
begins from whatever state the game variables are in.

## Characters

None. No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` at (-160, 0, 8) | |
| Exits | The eight panels | Each one spawns its own level change when shot |

No secret. The map calls `noIntermission()`.

## ArenaVM status

- `--arena-visit-check ent-deck` stopped at 45 s with 0 triggers left (the map has none) and 8
  threads waiting: `onToMission1Wait` to `onToMission8Wait`, each waiting for its panel to be shot.
  The check does not fire weapons, so this is the expected result; shooting the panels has not been
  tried.

## Sources

Read from the player's own data at run time: the map's entities and `maps/ent-deck.scr`. No script
bodies are copied here.
