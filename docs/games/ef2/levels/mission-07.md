# Mission 7: The Attrexian colony

| | |
|---|---|
| Maps | 5, played in a fixed order with no branches |
| Reached from | [`m6-exterior`](m6-exterior.md), the end of [Mission 6](mission-06.md) |
| Leads to | [`m8l1a-drull_ruins2`](m8l1a-drull_ruins2.md) |
| ArenaVM status | All five levels play through from start to exit by recorded routes, one level at a time (25 December 2026). The routes are for a player who can die, though not every play survives: 5 of 6 do in `m7l1b`, about half in `m7l2c`. Not played by hand. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m7l1a-attrexian_colony`](m7l1a-attrexian_colony.md) | Landing, the city gates, the city engineer, the first quad | `trigger_changelevel` in the sewer, to `m7l1b-attrexian_colony` |
| 2 | [`m7l1b-attrexian_colony`](m7l1b-attrexian_colony.md) | Sewers: power, trapped colonists, the basher pit, the reunion | Script (`levelExit`), to `m7l2a-attrexian_colony` |
| 3 | [`m7l2a-attrexian_colony`](m7l2a-attrexian_colony.md) | Junkyard outside the factory | `trigger_changelevel`, to `m7l2b-attrexian_colony` |
| 4 | [`m7l2b-attrexian_colony`](m7l2b-attrexian_colony.md) | Factory: lift power, crushers, the gas chamber | `trigger_changelevel`, to `m7l2c-attrexian_colony` |
| 5 | [`m7l2c-attrexian_colony`](m7l2c-attrexian_colony.md) | Platform, quad fight, the crash site | Script, after the closing cinematic, to `m8l1a-drull_ruins2` |

`ent-deck.scr` also names a map `m7l3-attrexian_colony`, and `maps/m7/m7l3_dialog.scr` exists, but no
pak has that map; nothing in this mission leads to it.

## Summary

Sydney lands the Hazard Team at an Attrexian colony overrun by exomorph aliens. The team forces the
clamped city gate, gets through a broken security trap, and finds a technician who can work the
inner doors. Two trapped colonists lead them toward the sewers, until a huge four-legged alien kills
one of them; Munro brings it down and breaks into the sewer below the street.

In the sewers Munro is cut off from the team. He restores power, frees a group of trapped colonists,
crosses a pit with a basher, and meets up with the others before climbing back to the surface.
The search now is for an elderly Idryll, Inigor.

Outside a factory the team fights through a junkyard, then climbs the factory floor by floor:
restoring lift power, dodging flames and pistons, finding a dying engineer, and welding shut the gas
leaks in a sealed chamber. From a platform on the far side Munro watches Inigor's shuttle get knocked
out of the sky by another of the large aliens. At the crash site there is no trace of him, and the
team beams out.

## Sources

Read from the player's own data: the level scripts, the map entities and the objective and dialogue
text under `loc/eng/`. No dialogue, objective text or script bodies are copied here.
