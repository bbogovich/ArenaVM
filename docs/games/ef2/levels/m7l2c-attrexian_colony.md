# Mission 7: The crash site (`m7l2c-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 5 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m7l2b-attrexian_colony`](m7l2b-attrexian_colony.md), out of the factory |
| Leads to | [`m8l1a-drull_ruins2`](m8l1a-drull_ruins2.md), after the closing cinematic |
| Script | `maps/m7l2c-attrexian_colony.scr`, with `global_flyin`, `global_transporter` and `global_archetype` |
| ArenaVM status | Plays from start to finish on the real game loop, by the recorded route `scripts/drives/ef2/m7l2c-attrexian_colony.drive`, with a player who can die (2 of 3 plays, 26 December 2026). Not played by hand. |

## What happens

The script first shows and immediately completes the factory objectives carried over from the
previous maps (**EnterFactory**, **ExploreFactory**, **RestoreLiftPower**), leaving
**FindElderlyIdryll** open.

1. **Platform.** From a high landing platform, a shuttle (`drull_shuttle`) takes off
   (`platformShuttle_takeoff`). A quad alien launched by `global_flyin` slams into it; Inigor is heard
   saying they have been hit, and the shuttle goes down over the horizon. The script suggests Inigor is
   the elderly Idryll the team was looking for.
2. **Quad fight** (`platformQuad_land`). The quad crashes onto the platform and attacks.
   **InvestigateCrash** is shown. Its death thread (`platformQuad_death`) has Sydney check in over the
   radio and autosaves.
3. **Down and across.** A platform lift (`platformLift_*`), the factory's back door, a lift, a garage
   door (`gdoor_*`) and two city doors (`citydoor1_*`, `citydoor2_*`), each opened by a switch. A deep
   fall is guarded by a `trigger_hurt` named `deathfall`, switched on and off as the player passes
   (`attrexianDeathFall*`).
4. **Crash site.** A trigger at (800, -800, 280) (`crashSiteAliens`) spawns four aliens
   (`endAlien1..4`, from `func_spawn` `t343`: two bashers and two chewers). When all four are
   dead, `crashSiteTrigger` at (2624, -3168, 200) is enabled. Touching it (`crash_site_dialog`)
   completes **FindElderlyIdryll** and **InvestigateCrash**. Munro has Sydney scan the Idryll
   shuttle's crash site; she finds no lifesigns, so Inigor is either dead or gone, and Munro
   asks to be beamed up.
5. **Ending** (`levelEnding`). A cinematic shows a shuttle flying off into space.
   `levelEnding_skipThread` changes level to `m8l1a-drull_ruins2`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Sydney | `char/hazardteam_sydney.tik` | Pilot, heard over the radio |
| Inigor | `char/inigor-noweapon.tik` | Heard as his shuttle is hit; hidden |
| Picard | `char/starfleet_picard.tik` | Placed; no script role found |
| Munro | `char/hazardteam_munro.tik` (`cinematicMunro`) | Cinematic stand-in |

Enemies: the platform quad (`char/alien-type3-quad.tik`), a cruiser turret, ambush chewers and
bashers from `func_spawn` spawners, and the four crash-site aliens.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `levelEnding_skipThread` | Spawns `trigger_endlevel` with map `m8l1a-drull_ruins2` and fires it |
| Gate | `crashSiteTrigger` | Not triggerable until `endAliensDeath` has counted four deaths |
| Missing threads | `trigger_once` at (-560, 2984, 236) (`shuttle_door_change`), (800, 764, 224) (`shuttle_end_landing`), (800, 76, 224) (`warning`) | These thread names are not defined in the script, so the triggers do nothing |
| Secrets | `trigger_secret` at (-2176, 2720, 104) and (-464, -944, 96) | Golden starships `secret_goldenstarship_rom-warbird` and `secret_goldenstarship_sovereign` beside them |

## ArenaVM status

Staged runs in the real loop on 23 December 2026 (jumping to each place, player unharmed): killing the
four crash-site aliens enabled `crashSiteTrigger`; touching it completed **FindElderlyIdryll** and
**InvestigateCrash**, the scan and the closing scene played, and the level changed to `m8l1a`.


Played from its start to `m8l1a` by the recorded route on 25 December 2026, 4 of 4, with auto-aim and a
player who couldn't die: the shuttle, the quad fight, both lifts, the garage, the city doors, the four
crash-site aliens and the closing scene. Since 26 December the route is for one who can die: it goes back to the
consoles at (288, 3360) after the street fight, as the last four aliens take about 40 to 70 health.

- The shuttle's trigger (`platformShuttle_takeoff`) is under the platform lift, so the scene starts once
  the lift goes down. The quad lands on the ledge below.
- The terminals at (-960, 3360, 888) and (-960, 3424, 888) stand out into the walkway; pass south of them.
- `openportal` and `closeportal` do nothing.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
