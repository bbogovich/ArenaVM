# Mission 11: Drull Ruins 3

The last mission. Munro returns to the Drull ruins on a lava world to stop the renegade Romulan
leader and the alien force he commands. The first level is fought alongside Korban against rebel
Romulans; from the second level on Munro is alone. It ends with two boss fights: the Romulan
leader, then a giant serpent creature, after which Munro beams out and the game moves to the
ending.

Reached from the last Enterprise visit: [`ent-deck7a`](ent-deck7a.md), through `maps/igm8/ent-deck7a-mission8.scr`.

| # | Map | In short | Exit |
|---|---|---|---|
| 1 | [`m11l1a-drull_ruins3`](m11l1a-drull_ruins3.md) | Open ruins with Korban; sniper towers, an elite quadruped, then a wave fight and the alien commander; allied Romulans and Picard arrive | Script, after the commander dies |
| 2 | [`m11l2a-drull_ruins3`](m11l2a-drull_ruins3.md) | Alone through rebel-held ruins while the ground shakes; a rebel voice taunts over the speakers | Final lift, then `trigger_changelevel` |
| 3 | [`m11l3a-drull_ruins3_boss`](m11l3a-drull_ruins3_boss.md) | Lava caves; predators, two elite quadrupeds, tricorder doors, and a second alien commander | `trigger_changelevel` behind a door that opens when the commander dies |
| 4 | [`m11l3b-drull_ruins3_boss`](m11l3b-drull_ruins3_boss.md) | The Romulan leader behind shield panels, then a four-stage serpent boss with crab waves | Script, after the serpent dies, to [`m12-end`](m12-end.md) |

Objectives: `FindEntrance` and `DefeatAlienCommander` (level 1), `StopCommander` (levels 2 to 4),
`DefeatUberMorph` (level 4).

There is no `m11l1b` map, although `m11l1b_dialog.scr`, a dialogue file and a loadout function
for it exist.

## ArenaVM status

Levels 1 and 2 play through from start to exit by recorded routes, with a player who can't die (25 December 2026).
Levels 3 and 4 haven't been played through: the staged visit check stops at their boss fights, which it can't
fight. Details are on each level's page.
