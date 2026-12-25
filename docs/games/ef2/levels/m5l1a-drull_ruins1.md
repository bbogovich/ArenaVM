# Idryll ruins 1a: the scientists' camp (`m5l1a-drull_ruins1`)

| | |
|---|---|
| Part of | Mission 5, Idryll ruins, map 1 of 5 (`m5l1a`, `m5l1b`, `m5l2a`, `m5l2b`, back to `m5l2a`, `m5l2c`) |
| Reached from | The Enterprise, visit 3: `maps/igm3/ent-deck7a-mission3.scr` spawns the change of level |
| Leads to | [`m5l1b-drull_ruins1`](m5l1b-drull_ruins1.md), by script (`endOfLevel`) |
| Script | `maps/m5l1a-drull_ruins1.scr`, with `maps/m5/m5l1a_dialog.scr`, `maps/igm_common/ent_cin_igm247.scr` and the shared `global_*` scripts |
| ArenaVM status | Played through by a drive (`scripts/drives/ef2/m5l1a-drull_ruins1.drive`, December 2026): 36 s, scenes skipped. |

## What happens

A short outdoor map. `Intro4` (the shared Enterprise approach scene) plays, then `cinematicIntro`
plays the `m5l1a_intro` cinematic of the team beaming down. `ProceedToLifeforms` is shown. The
script also shows `InvestigateArea`, which the `m5l1a-drull_ruins1` objective block does not
define.

The script spawns the away team (Munro as a scene stand-in `scriptmunro`, Korban, Chell, Telsia)
and seven Idryll scientists (`idryll1..7`) who idle with random animations and tricorder use.

1. **Camp.** Walking into the camp (`campSequence1`) plays the `m5l1a_campsite` cinematic. Its end
   (`campSequence1_skipThread`) completes `ProceedToLifeforms`, shows `EnterRuins`,
   `FindScientists` and `FindScouting`, moves the waypoint to the cave, and enables three ambient
   conversations between pairs of scientists (`idryllConversation1..3Thread`).
2. **Exit.** `endOfLevel` (a `trigger_once` at the cave mouth, (12800, -5760, 0)) changes level to
   `m5l1b-drull_ruins1`. The script never disables it, so it is not gated on the camp scene.

Killing any scientist fails the mission (`drullKillThread`, reason `CivilianKilled`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Korban, Chell, Telsia | `char/hazardteam_kourban.tik`, `hazardteam_chell.tik`, `hazardteam_telsia.tik` | Away team, spawned by script |
| `scriptmunro` | `char/hazardteam_munro.tik` | Scene stand-in |
| Idryll scientists | `char/drull_scientist-male.tik`, `-male2.tik`, `-female2.tik` | Seven civilians, health 200, must not die |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `endOfLevel` at (12800, -5760, 0) | Script change of level; a `trigger_exit` is at (12640, -5888, 0) |
| Locked doors | `triggerLockedDoor` (two use triggers) | Play a refusal beep only |
| Secret | `trigger_secret` at (8288, -10336, 504) | `gs_centaur` at (8276, -10336, 496) |
| Missing thread | `triggerCallTeamInsideCaves` at (12192, -6144, 32) | Names thread `threadCallTeamInsideCaves`, which no script defines |

## ArenaVM status

- `scripts/drives/ef2/m5l1a-drull_ruins1.drive` plays it through the real game loop, both opening scenes and the
  camp's skipped: `ProceedToLifeforms` completes as the camp scene ends, and the exit leads to
  `m5l1b-drull_ruins1`.
- `--arena-visit-check m5l1a-drull_ruins1` (staged, not a play-through) showed
  `ProceedToLifeforms`, walked into the camp trigger at 2 s, was held by the campsite scene until
  about 36 s, then walked to the cave and **reached its exit at 38.5 s**. `ProceedToLifeforms` did
  not register as complete before the level ended, so the campsite scene's end thread had either
  not run or not finished; not investigated.
- The traced script check reported 7 commands aimed at absent entities.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
