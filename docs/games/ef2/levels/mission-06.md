# Mission 6: The Enterprise under attack

| | |
|---|---|
| Maps | 5, played in a fixed order with no branches |
| Reached from | [`ent-deck1_bridge`](ent-deck1_bridge.md) during the fourth Enterprise visit (IGM 4) |
| Leads to | [`m7l1a-attrexian_colony`](m7l1a-attrexian_colony.md) directly, the start of [Mission 7](mission-07.md); there is no Enterprise visit in between |
| ArenaVM status | Not played through. Only `m6-deck8_redalert` reached its exit in `--arena-visit-check`, and only because its spawned enemies never appear. `m6-deck16_engineering`, `m6-deck1_bridge_redalert` and `m6-exterior` each stop at a fight or a turret that ArenaVM does not yet support. |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m6l0-attack`](m6l0-attack.md) | Cutscene: the Enterprise is torpedoed with its shields down | Script, to `m6-deck8_redalert` |
| 2 | [`m6-deck8_redalert`](m6-deck8_redalert.md) | Deck 8: repel boarders, help Tuvok, Korban and Jurot | Script, in the Jefferies tube behind sickbay, to `m6-deck16_engineering` |
| 3 | [`m6-deck16_engineering`](m6-deck16_engineering.md) | Main engineering: stop the bombers and save the warp core | Turbolift, by script, to `m6-deck1_bridge_redalert` |
| 4 | [`m6-deck1_bridge_redalert`](m6-deck1_bridge_redalert.md) | Bridge fight beside Picard | Script, after the closing cinematic, to `m6-exterior` |
| 5 | [`m6-exterior`](m6-exterior.md) | On the hull in a space suit: saboteurs, then a turret against the Idryll command ship | Script, to `m7l1a-attrexian_colony` |

### How the mission is entered

`maps/igm4/holodeck_IGM4.scr` names a map `m6-deck1_bridge`, but the lines are commented out and no
pak has that map. The mission actually starts from the IGM 4 bridge: once the visit's room counter
reaches 10, `maps/igm4/ent-deck1_bridge-mission4.scr` plays a short scene with an Idryll captain on
the viewscreen, sets `game.globalMissionEnterprise` to 6, and changes level to `m6l0-attack`.

## Summary

The Hazard Team is about to beam down when the Enterprise lowers its shields, and an Idryll warship
under Krindo cripples it with torpedoes. Krindo announces he will take the ship as revenge, and Idryll
boarders beam aboard.

Munro fights his way across deck 8, helping Tuvok hold a corridor, Korban hold the cargo bay and Jurot
hold sickbay, then crawls through the Jefferies tubes to engineering. There, with Barclay, he fights
off Idryll trying to bomb the warp core while it overheats, and either bleeds off its energy or ejects
it. He takes the turbolift to the bridge, arms Picard, and they hold the bridge together.

Krindo still refuses to give up, and Idryll craft on the hull are tapping into the ship's systems.
Munro goes out onto the hull, disables three sabotage devices against a timer, then mans a photon
turret to knock out the Idryll command ship's weapons, engines and warp drive without destroying it.
The story moves straight on to the Attrexian colony.

## Sources

Read from the player's own data: the level scripts, the IGM 4 scripts, the map entities and the
objective and dialogue text under `loc/eng/`. No dialogue, objective text or script bodies are
copied here.
