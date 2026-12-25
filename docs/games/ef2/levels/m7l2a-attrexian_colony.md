# Mission 7: The junkyard (`m7l2a-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 3 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m7l1b-attrexian_colony`](m7l1b-attrexian_colony.md), up the sewer exit shaft |
| Leads to | [`m7l2b-attrexian_colony`](m7l2b-attrexian_colony.md), through the factory entrance |
| Script | `maps/m7l2a-attrexian_colony.scr`, with `global_flyin` and `global_archetype` |
| ArenaVM status | Plays from start to finish on the real game loop, by the recorded route `scripts/drives/ef2/m7l2a-attrexian_colony.drive`, with a player who can die. Not played by hand. |

## What happens

A short outdoor level in rain and lightning. Objectives (from `m7l2-attrexian_colony`, shared by the
three `m7l2` maps): **EnterFactory** and **FindElderlyIdryll**.

1. **Junkyard.** Three lurkers are placed by the script five seconds in (`junkyardStart`). Walking on
   sets off waves (`junkyardSpawnWave1`, `2`, `3`, `5`): lurkers and chewers fly in from launchers
   (`globalFlyin_SpawnLaunch`) or appear from `func_spawn` spawners. Wave 5 launches a quad alien,
   which crashes down when it touches `junkyardQuad_land` and attacks.
2. **Crane.** A crane is assembled and animated by `setupCrane`; it appears to be scenery.
3. **Factory entrance.** A switch (`factory_outerdoor1_switch1`) opens the factory's outer door for
   four seconds, then closes it again; it can be used again.
4. **Exit.** Past the door, the `trigger_changelevel` `t439` changes level to
   `m7l2b-attrexian_colony`.

Several doors are locked and only beep when used (`setupLockedDoors`, `attrexianDoorBeepReject`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Attrexian colonist | `char/attrexian-m7-noweapon-colonist-m.tik` | One placed, no script role found |

Enemies: lurkers (`char/alien-type1a-lurker.tik`), chewers (`char/alien-type1b-chewer.tik`), a quad
(`char/alien-type3-quad.tik`) and two cruiser turrets (`char/alien-type2b-cruiser-turret.tik`).

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` `t439` at (-240, -3504, 496), map `m7l2b-attrexian_colony` | A `trigger_exit` at (-160, -3304, 256) marks the area |
| Factory door | Switch `factory_outerdoor1_switch1` | Opens `factory_outerdoor1` for four seconds |
| Secrets | `trigger_secret` at (628, -2684, 96) and (472, -424, 304) | Golden starships `secret_goldenstarship_Idryll` and `secret_goldenstarship_galaxy` beside them |

## ArenaVM status

- `--arena-visit-check m7l2a-attrexian_colony` (a staged check, not a play-through) showed
  **FindElderlyIdryll** and **EnterFactory**, walked through the four junkyard waves and the quad's
  landing, and reached the exit at 14 s.
- December 2026: played through on the real game loop by the recorded route, seven times out of
  seven with a player who can't die (hurt 224 to 344 in the last three). One who can die, and who stops to fight
  and steps back from whatever comes close, mostly loses 5 to 10 health (three of four; the quad killed the fourth). The
  route leaves the quad alive and runs past it.
- Until then the level could not be played: the two junkyard doors opened by one leaf only, and every alien
  the script launches fell outside the map instead of landing in the yard.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. No dialogue or script bodies are copied here.
