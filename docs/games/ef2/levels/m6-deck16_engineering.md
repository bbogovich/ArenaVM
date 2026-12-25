# Mission 6: Main engineering (`m6-deck16_engineering`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 3 of 5. See [Mission 6](mission-06.md) |
| Reached from | [`m6-deck8_redalert`](m6-deck8_redalert.md), through the Jefferies tube from sickbay |
| Leads to | [`m6-deck1_bridge_redalert`](m6-deck1_bridge_redalert.md), by the turbolift once the warp core is safe |
| Script | `maps/m6-deck16_engineering.scr`, with `global_spawnWave`, `global_array`, `global_tricorderMod`, `global_tricorderKeypad`, `global_tricorderRoute`, `global_cinematicFX` and `maps/m6/m6-deck16_dialog.scr` |
| ArenaVM status | Plays from start to exit by a recorded route, with a player who can die (25 December 2026). See below. |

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
   core faster. Before the bomb run, destroying more than six objects yourself (`handleDestructivePlayer`) blows it.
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

- `scripts/drives/ef2/m6-deck16_engineering.drive` plays the level from the ladder shaft to the turbolift through the
  real loop, with a player who can die (25 December 2026, 7 of 8 seeds, stopping at the health console at
  (-3306, -912) before the core; without that stop 5 of 10). The waves of bombers and defenders arrive,
  clearing them completes **ClearEngineering** and **PreventBombs**, and the power puzzle (held through with the
  tricorder) completes **ReRoutePower**. What keeps the player alive is stopping to fight whoever shows (`wary`) and stepping out of the way
  of shots (`dodge`).
- A bomber killed within 0.1 s of beaming in isn't in its group yet, so the group's death thread never runs and no
  more waves come. The original counts deaths the same way (gamex86.dll `0x1023d404`), and only someone already
  firing at the spot could do it. The recorded player waits 0.3 s when somebody appears.
- Taking too long over the power puzzle (about 90 s after the area was secure, in two runs) brings the
  **EjectWarpCore** branch, as the script means it to. Ejecting the core hasn't been tried.
- The core itself can be shot: each of `triggerWarpCore_Top`, `_Middle` and `_Bottom` has 100 health, and
  destroying one blows the core. Weapon 3's spreading shots do it by accident, and so do enemies firing at a
  player who stands in front of it. Shooting up more than six other pieces of equipment blows it as well
  (`handleDestructivePlayer`). 2 plays of 18 ended in a failed mission with the player alive; which of these it was
  wasn't traced.
- `openportal` and `canshakecamera` are counted as not implemented.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/`. No dialogue or script bodies are
copied here.
