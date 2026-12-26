# Drull Ruins 3, the final battle (`m11l3b-drull_ruins3_boss`)

| | |
|---|---|
| Part of | [Mission 11](mission-11.md), level 4 of 4 |
| Reached from | [`m11l3a-drull_ruins3_boss`](m11l3a-drull_ruins3_boss.md), through its `trigger_changelevel` |
| Leads to | [`m12-end`](m12-end.md), through a `trigger_changelevel` the script spawns in `finalBoss_end` |
| Script | `maps/m11l3b-drull_ruins3_boss.scr`, with `maps/m11/m11l3b_dialog.scr`, `m11_beamInAmmo.scr` and the global scripts |
| ArenaVM status | Plays through from start to the ending by a recorded route, with a player who can die (3 of 4 plays, 26 December 2026). |

## What happens

The game's last fight, in two parts, in a lava chamber.

1. A trigger at (-80, 5216, -16) starts `introCinematic`: Munro walks in and confronts the
   renegade Romulan leader (`renegade_romulan`), who sits at a control station. When it ends, a
   bridge drops into place (`firstBridge`) and objective `StopCommander` continues.
2. **The Romulan leader.** He has 500 health, shown on a boss bar through a stand-in actor
   (`fakeboss`) that copies his health. He is solid only while one of three shield panels is open;
   the panels open in turn (`shieldPanelOpen`), and photon emitters fire at the player while one
   is open. Crab creatures rise from the lava in waves (`spawnWaves`) meanwhile. Four doors to
   power-up consoles open one after another in a loop (`runPowerupConsoles`).
3. When his health reaches 1, `commanderDestroyedCinematic` plays: `StopCommander` is completed,
   an autosave is made, and a huge serpent creature (`finalboss`) rises from the lava. Objective
   `DefeatUberMorph` is shown.
4. **The serpent.** It has 3500 health and four stages, changing at 75%, 50% and 25%
   (`finalBoss_watchHealthAndChangeStages`). Each change plays a short scene in which it loses a
   body section (a surface is hidden), then it continues with a different behaviour package
   (`snake_stage1..4`). It surfaces at seven nodes (`bossnode1..7`), choosing the one nearest the
   player; surfacing under a bridge blows the bridge up, with a push trigger throwing the player
   clear. It fires homing lava projectiles. Crab waves continue, larger after each stage.
5. Its death (`finalBoss_killthread`) completes `DefeatUberMorph` and plays the closing scene: the
   creature dies in the lava in slow motion, the chamber starts to collapse, and Munro beams out.
   `finalBoss_end` then changes level to `m12-end`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Renegade Romulan leader | `char/romulan-m10-commander-pistol-m.tik` (`renegade_romulan`) | First boss. Clips are named `suldok_*` |
| Serpent | `char/alien-type6-snake.tik` (`finalboss`) | Final boss, four stages |
| Crabs | `char/alien-type6-crab.tik` | Spawned in waves from 16 `func_spawn` entities `spawner1..16` |
| Munro | `models/char/hazardteam_munro.tik` (`munro`) | Spawned hidden; used in the stage scenes |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script, `finalBoss_end` | Spawns and fires a `trigger_changelevel` to `m12-end`, after the serpent's death scene |
| Secret | `trigger_secret` at (192, 2260, -1044) | Beside a Romulan rad gun (`weapons_romulan-radgun`) at (184, 2264, -1056) |
| Bridge safety | `explodingBridge1SafetyTrigger`, `explodingBridge2SafetyTrigger` | Push triggers, armed only while a bridge blows |
| Power-up rooms | `powerupDoor1..4` | Open in turn, about one at a time |

## ArenaVM status

- `scripts/drives/ef2/m11l3b-drull_ruins3_boss.drive` plays the whole level through the real game loop, with a player
  who can die, on to `m12-end` (3 of 4 plays, 26 December 2026). The Romulan leader falls in about half a minute to the
  Idryll rifle from the near end of his bridge, (0, 2700); the serpent takes three to four minutes with the
  tetryon gun from the health console at (231, 2321): four seconds' fire, three at the console, and every third time the
  energy console beside it. The scene before leaves the player on a ledge: straight on is lava, so by (0, 4640) to the bridge.
- The opening scene leaves the player at `fakeplayerEntranceNode` (-232, 4712), past the bridge that then falls.
  Until 25 December 2026 they were left on the bridge, and fell into the lava with it.
- `--arena-visit-check m11l3b-drull_ruins3_boss` (a staged check that moves the player trigger to
  trigger, not a play-through): walks into `introCinematic` at 1 s, the opening scene plays, and
  the check stops at 57 s with 1 trigger left and 7 threads waiting. Those are the Romulan leader
  fight (`runShieldPanelAttack`, and `monitorCommanderHealth` waiting for his health to drop),
  three `spawnWaves` threads, the power-up door loop and the `earthquakes` loop. The check
  doesn't fight, so it stops here.
- The serpent's stages rely on `getstage`, `gotonextstage` and `usebehaviorpackage`. ArenaVM's
  actor code handles all three (`getstage` answers the stage its state machine has moved to,
  added November 2026). See [ARENAVM.md](../../../../ARENAVM.md#known-gaps) on
  bosses: AI is a first pass, and projectiles are drawn as instant shots.

- December 2026: the Romulan leader wasn't drawn at all. His TIKI names its clips' folder with a
  leading slash, which ArenaVM kept, so it found none of his clips. Seen since in captures: his
  scenes, shots wearing him down to 1 health and the scene that follows, and the serpent's fight
  into its second stage (surfacing, rockets, going under, crabs, the scene between stages). The
  player couldn't die in these tests, and stood where they were put. The serpent has been
  beaten twice (about 90 seconds each, aim help on), and its death and the change to `m12-end` follow.
- What had stopped the fight: hidden characters didn't think, so the serpent, which its script
  hides, never surfaced; its `WatchEntity` moves never ended; it sank to the floor of the lava
  though its definition says it can `fly`; and `removeActorsNamed` did nothing, so crabs bit the
  frozen player to death during the scene between the two bosses.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
