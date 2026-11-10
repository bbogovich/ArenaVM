# Drull Ruins 3, part 2 (`m11l2a-drull_ruins3`)

| | |
|---|---|
| Part of | [Mission 11](mission-11.md), level 2 of 4 |
| Reached from | [`m11l1a-drull_ruins3`](m11l1a-drull_ruins3.md), by script |
| Leads to | [`m11l3a-drull_ruins3_boss`](m11l3a-drull_ruins3_boss.md), through `trigger_changelevel` `triggerChangeLevel` at the bottom of the final lift |
| Script | `maps/m11l2a-drull_ruins3.scr`, with `maps/m11/m11l2a_dialog.scr`, `m11_groupSpawn.scr`, `m11_beamInAmmo.scr` and the global scripts |
| ArenaVM status | Runs to the final lift in the staged check; the lift was not set off (see below). Not played by hand. |

## What happens

Munro goes on alone into the ruins, through Romulan rebels, while the earth shakes.

1. A short camera scene (`m11l2a_introcam`) shows a lift carrying Munro down (`startLiftMove`,
   492 units). Objective `StopCommander` is shown.
2. A rebel leader taunts Munro over the speakers at three triggers (`romulanLine1..3`). The
   speaker is a hidden, non-solid actor, `romulanForDialog`. Lines 1 and 3 also autosave.
3. Rebel groups wake by trigger (200, 201, 301, 400, 500, 600, 700, 800, 1000). At group 400 the
   door behind the player (`ambushDoor1`) shuts and locks; killing the `group400Target` actors
   unlocks `ambushDoor2` and sends group 500 in.
4. Throughout, `earthquakes` shakes the view every so often and drops rock debris near the player.
5. At the end, the player steps onto the final lift and uses its panel. The lift goes down 1024
   units and fires `triggerChangeLevel`.

Started directly, the level gives the same weapons as `m11l1a`. Arriving from `m11l1a`, it gives
nothing new (`globalLoadout_m11l2a_drull_ruins3`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Romulan rebels | `char/romulan-m11-rebel-*.tik`, one `romulan-m2-rebel-rifle-f.tik` | Enemies, about 35 placed, mostly in numbered groups |
| Rebel leader's voice | `char/romulan-m11-rebel-pistol-m2.tik` (`romulanForDialog`) | Hidden, speaks only |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_use` `finalLiftMoveTrigger` at (4926, -5075, 57), then `trigger_changelevel` at (4852, -5128, -164) | `finalLiftMove` only runs while `finalLiftUsable` is 1, which a `trigger_EntryAndExit` on the lift sets on entry (`activateFinalLift`) and clears on exit |
| `trigger_exit` | (4856, -5120, -12) | Marks the lift |
| Big door | Trigger `drull_bigdoor_trigger` at (0, -1196, 96) | `drull_bigdoorM11` opens a four-part door in steps |
| Locked doors | Two `trigger_use` with `doorLocked` | Play a locked sound only |
| Lava lift | Two shootable `trigger_multiple` (health 1) | `lavaSecretDown` / `lavaSecretUp` move `lavaSecretLift` 432 units |
| Steam jets | `trigger_EntryAndExit` at (5372, -40, 176) | Starts a cycle of hurting plasma jets (`secretSteamN`) on entry, stops on exit |
| Secrets | Four `trigger_secret` | One behind a structural-integrity breakable (`secret1Remove`) |
| Golden starships | `secret_goldenstarship_intrepid`, `_Idryll`, `_galaxy` | Collectibles |
| Ammunition | `beamInFedAmmo` triggers | Federation ammunition beams in |

Three floating rock platforms (`func_fulcrum` `floatingRock1..3`) tip under weight. The map also
names threads `triggerFloatingRock1` and `triggerFloatingRock3`, which no script defines.

## ArenaVM status

- `--arena-visit-check m11l2a-drull_ruins3` (a staged check that moves the player trigger to
  trigger, not a play-through): walks every trigger in order, shows `StopCommander`, reaches the
  final lift's use trigger at 26 s, then stops at 72 s with 5 repeatable triggers left. The one
  waiting thread is the `earthquakes` loop. The level did not end.
- Why the lift didn't run is not confirmed. The check presses use every two seconds but stays one
  second at each trigger, and at the lift panel no press fell inside that second. Separately,
  ArenaVM runs a `trigger_EntryAndExit`'s plain `thread` key while the player is inside and
  doesn't read `entrythread`/`exitthread`; here both name `activateFinalLift`, so the lift should
  arm, but the check doesn't visit that class of trigger.
- Script-check trace (no triggers visited): one command aimed at an absent entity; no unimplemented
  commands listed for this level.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
