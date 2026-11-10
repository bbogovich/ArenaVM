# Mission 6: Main engineering (`m6-deck16_engineering`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 3 of 5. See [Mission 6](mission-06.md) |
| Reached from | [`m6-deck8_redalert`](m6-deck8_redalert.md), through the Jefferies tube from sickbay |
| Leads to | [`m6-deck1_bridge_redalert`](m6-deck1_bridge_redalert.md), by the turbolift once the warp core is safe |
| Script | `maps/m6-deck16_engineering.scr`, with `global_spawnWave`, `global_array`, `global_tricorderMod`, `global_tricorderKeypad`, `global_tricorderRoute`, `global_cinematicFX` and `maps/m6/m6-deck16_dialog.scr` |
| ArenaVM status | Not playable through. The start is a ledge above a ladder shaft, and the warp-core fight depends on spawning that ArenaVM does not do. |

## What happens

Objectives come from `m6-deck16_engineering`: **RepelInvaders** and **GetToEngineering** at the
start.

1. **Arrival.** Munro starts on a ledge at (-3402, -2212, 264) in a Jefferies tube shaft. A
   `trigger_ladder` at (-3342, -2252, 208), spanning z 32 to 384, leads down to the deck. Two Idryll
   run at him in the corridor (`idryllStart_RunToPlayer`, `idryllStart_AIOn`) and the engineering
   blast door starts to close (`puzzleWarpCore_CloseBlastDoor`).
2. **Barclay calls Munro over** (`triggerCallMunro`, thread `puzzleWarpCore_ChiefCallsMunro`). The
   warp core overheats, the crew evacuates, and Barclay waves Munro to him.
3. **Bomb run.** Reaching Barclay completes **GetToEngineering** and plays `cinematicBombPlant`: Idryll
   beam in and plant a bomb. Then **ClearEngineering** and **PreventBombs** start, with a warp-core
   temperature bar on the HUD (`warpCoreTemp`). Five waves (`WCORE_BOMB_WAVES`) each bring two
   bombers, who run to bomb positions, and defenders who cover them. Destroyed equipment heats the
   core faster; destroying more than six objects yourself (`handleDestructivePlayer`) blows it.
4. **Area secure** (`puzzleWarpCore_AreaSecure`). The crew comes back and the blast door opens.
   **ReRoutePower** asks Munro to use the tricorder on an energy panel (`brushTricorderPanel1`, a
   route puzzle) to bleed energy from the core.
5. **Eject, if needed.** If the core has gone past critical by then, Barclay calls for an ejection:
   **EjectWarpCore** opens an override panel (`brushTricorderPanel2`, a keypad puzzle); Barclay gives
   the code in dialogue. Solving it plays `cinematicWarpCoreEject`.
6. **Done** (`puzzleWarpCore_Done`). Telsia calls from the bridge; **GetToBridge** is shown and the
   turbolift is powered (`turboliftActive`).
7. **Exit.** Using the turbolift (`turboliftUse`) plays the lift sounds and changes level to
   `m6-deck1_bridge_redalert`. Before the core is safe the lift only beeps an error.

If the timer reaches meltdown (`puzzleWarpCore_MasterLoop`, `WCORE_PUZZLE_MAXIMUM_SECONDS` = 600),
the core blows and `cinematicDeath` shows the Enterprise exploding before the mission fails.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Barclay | `char/starfleet_barclay-M6.tik` | Chief engineer, immortal |
| Engineers | `char/starfleet_crew-male2-dallas.tik`, `char/starfleet_crew-female2.tik` and others (`crewEngineer1..5`) | Evacuate, then return |
| Telsia | `char/hazardteam_telsia.tik` | Placed with AI off; speaks from the bridge at the end |

Enemies: Idryll, `char/idryll-m6-rebel-pistol-shield-*.tik` at the start; bombers and defenders
are spawned from `func_spawn` spawners with tikis chosen by `setupBomberSpawners_PickTiki` and
`defenderSpawnWave_PickTiki`.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_use` at (-1303, -392, 80), thread `turboliftUse` | Changes level to `m6-deck1_bridge_redalert` once `turboliftActive` is set. `trigger_exit` `triggerExit` at (-1231, -437, 45) is made triggerable at the same time |
| Gate | Engineering blast door `doorEngineeringBlastDoor` | Closes as the player arrives, reopens when the area is secure |
| Mission failure | `puzzleWarpCore_BlowWarpCore` | Core meltdown, or the player destroying more than six objects |
| Collectible | `secret_goldenstarship_excelsior` at (-3472, 636, 528) | Golden starship |

`inaccessible_secret` (a door that opens after 200 uses of a trigger) is in the script, but no entity
calls it.

## ArenaVM status

**The start.** `--arena-walk-check` reports this map as the one that leaves the map while walking:
from feet at (-3402, -2212, 266) the check walks east for two seconds and ends at
(-3315, -2223, 205), not on the ground, ten seconds later. That walk takes the player off the
start ledge into the ladder shaft. Two `--arena-path-check` runs dropped from the same spot
((-3315, -2223, 205) and (-3342, -2225, 250)) fall to the deck floor at z 10 with no damage, so the
shaft has a floor; why the walk check stays at 205 was not established. The walk check runs without
the level script and without ladders. In the game proper the ladder is the way down: once the body
is within reach of the ladder volume, ArenaVM holds the player still unless they push forward, and
looking down while pushing climbs down (`src/arena/viewer.rs`). Climbing up the same ladder from the
bottom was checked with `--arena-path-check ... climb` and reaches z 338. Climbing down by hand has
not been checked.

**The fight.** Bombers and defenders are spawned with `spawnNow`, which ArenaVM does not implement.
`bomberSpawnWave_SpawnBomber` retries every 0.1 s until a bomber appears, so no wave ever arrives or
dies, `puzzleWarpCore_AreaSecure` is never reached, and the script suggests the warp-core timer then
runs to meltdown and fails the mission. `groupDeathThread`, which the waves also use, is not acted on
either. The two tricorder puzzles are minigames that ArenaVM replaces with holding F.

**Checks.**

- `--arena-visit-check m6-deck16_engineering` (a staged check, not a play-through) stopped at 63 s
  with 55 triggers left and no threads waiting. It showed **RepelInvaders** and **GetToEngineering**,
  passed the turbolift (which refused, as it should), then kept visiting `damageObjects_*` triggers;
  repeats of the same thread name do not count as progress, so it gave up before reaching Barclay.
- `openportal` and `canshakecamera` are counted as not implemented.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/`. No dialogue or script bodies are
copied here.
