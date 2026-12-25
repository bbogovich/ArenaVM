# Mission 6: Defending the bridge (`m6-deck1_bridge_redalert`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 4 of 5. See [Mission 6](mission-06.md) |
| Reached from | [`m6-deck16_engineering`](m6-deck16_engineering.md), by turbolift |
| Leads to | [`m6-exterior`](m6-exterior.md), when the closing cinematic ends or is skipped |
| Script | `maps/m6-deck1_bridge_redalert.scr`, with `global_spawnWave`, `global_array` and `global_cinematicFX` |
| ArenaVM status | Can be finished: `scripts/drives/ef2/m6-deck1_bridge_redalert.drive` (December 2026). The route finished four times of four. The battle took the test player 51 to 63 health from cover, with the phaser; standing in the open they died in 28 s. |

## What happens

1. **Opening** (`cinematicArm_TossRifle_Start`). An armature cinematic, `m6l1_picgun`, shows Munro
   arriving and tossing Picard a rifle. Its end thread, `cinematicArm_TossRifle_ArmEnd`, gives
   control back, shows Picard as a fighting ally and sets the objectives (from
   `m6-deck1_bridge_redalert`): **RepelInvaders**, and **GetToBridge**, which is completed a second
   later.
2. **Bridge fight.** Idryll beam in from five spawners (`spawner1` to `spawner5`) on the west and east
   sides and in a shielded group. Each death beams in a replacement until nine
   (`maxIdryllToSpawn`) have been killed. About one in five targets Picard instead of the player.
   Picard has 400 health and a boss health bar (`char/starfleet_picard_bosshealth.tik`); if he dies,
   `cinematicDeathBrig` shows the Hazard Team captured in the brig and the mission fails.
3. **Closing cinematic** (`cinematicEnd`, `bridgeBattle_done`). **RepelInvaders** completes. Tuvok and
   Telsia arrive by turbolift. Tuvok raises a field against further beam-ins. Krindo hails again and
   demands the ship; Picard refuses. Tuvok reports small Idryll craft on the ventral hull, tapping into
   the computer to take over command functions; he has limited them to one area. Picard sends Munro
   out onto the hull, and Munro walks into the turbolift.
4. `cinematicEnd_Skipthread` spawns a `trigger_changelevel` to `m6-exterior` and fires it.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Picard | `char/starfleet_picard_bosshealth.tik` | Fights alongside the player; his death fails the mission |
| Tuvok, Telsia | `tuvok`, `char/hazardteam_telsia.tik` | Closing cinematic |
| Munro | `char/hazardteam_munro.tik` | Cinematic stand-in |
| Krindo | `char/krindo-noweapon.tik` | On the viewscreen |
| Brig scene | `deathMunro`, `deathChell`, `deathJurot`, `deathChang`, `deathTelsia`, `deathSydney`, two Idryll guards | Failure cinematic only |

Enemies: Idryll beamed in by the script.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematicEnd_Skipthread` | Spawns `trigger_endlevel` with map `m6-exterior` and fires it |
| Turbolift trigger | `trigger_once` `triggerEnd_MunroInTurbolift` at (1512, -4752, 66) | Made triggerable after the fight. Its thread, `cinematicEnd_MunroInTurbolift`, does not exist in the script, so touching it does nothing |
| Unused changelevel | `trigger_changelevel` `triggerChangeLevel` at (-1600, -6336, -448) | No map set and not referred to by the script |
| Mission failure | Picard's death | `cinematicDeathBrig`, then `missionfailed` |
| Collectible | `secret_goldenstarship_galaxy` at (1944, -4544, 40) | Golden starship |

## ArenaVM status

- `ARENAVM_VISIT_FIGHT=1 --arena-visit-check m6-deck1_bridge_redalert` (November 2026, after `spawnnow` and spawner commands were implemented): the waves spawn and are killed, `RepelInvaders` completes at 22 s and the level changes to `m6-exterior` at 126 s. The bullets below are from before.
- `--arena-visit-check m6-deck1_bridge_redalert` (a staged check, not a play-through) showed
  **RepelInvaders** and **GetToBridge**, completed **GetToBridge** at 10 s, and stopped at 55 s with
  one trigger left (the turbolift trigger, still not triggerable) and 11 threads waiting. The thread
  that matters is `cinematicArm_TossRifle_ArmEnd`, in its loop waiting for nine Idryll deaths.
- Why: every `spawnnow` call returns nothing (the script check counts 454 calls in this level), so no
  Idryll ever appears and the death count never reaches nine. In addition, the death threads are set
  with script `killthread` calls, which ArenaVM ignores, so kills would not be counted either. The
  closing cinematic and the level change cannot be reached.
- The same applies to Picard's death thread (`$picard.killthread( "cinematicDeathBrig" )`): his death
  would not fail the mission in ArenaVM.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
