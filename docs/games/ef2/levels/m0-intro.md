# Prologue (`m0-intro`)

| | |
|---|---|
| Part of | The game's opening, between the training and mission 1 |
| Reached from | [`ent-training4`](ent-training4.md), through its thread `area4End` |
| Leads to | `m1l1a-borg_sphere`, through the script thread `exitRoutine` |
| Script | `maps/m0-intro.scr` |
| ArenaVM status | Reaches `m1l1a-borg_sphere`: in the visit check at 63 s, and in the real game loop continuing from `ent-training4` (November 2026). Not hand-tested. |

## What happens

A non-interactive prologue. The player is frozen and the screen letterboxed. A camera (`cam1`)
follows the spline `pathCinematicIntro_TempExterior` past a rotating sky dome (the `brecha-rift`
sky), while the script opens the `prologue` menu. That menu moves two text labels (`Prologue`,
`Prologue2`) up the screen over 54 seconds, and has a skip button whose `ServerThreadToRun` is
`exitRoutine`. Picard narrates three lines (`picard_intro6` to `picard_intro8`; calls for lines 1
to 5 are commented out). After the last line, or on skip, `exitRoutine` closes the menu, fades
out, removes Picard and changes level to `m1l1a-borg_sphere` with no intermission.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Picard | `char/starfleet_picard.tik` | Placed hidden, not solid, AI off at (800, -5024, -1808): the narrator's voice only |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `exitRoutine` | Spawns a `trigger_changelevel` to `m1l1a-borg_sphere` and fires it |
| Map trigger | `trigger_changelevel` `triggerChangeLevel0` at (-1600, -6336, -448) | Has no map set and the script doesn't use it |
| Secrets | None | |

## ArenaVM status

- November 2026: the visit check waits up to 240 s while a scene runs, and reaches the level
  change to `m1l1a-borg_sphere` at 63 s. A real game loop run started at `ent-training4` went on
  through this level into `m1l1a`. The notes below are from before.
- `--arena-visit-check m0-intro` (a staged check, not a play-through) has no triggers to visit and
  stops at 45 seconds, its idle limit, with `cinematicMain` still waiting for Picard's third line.
  That limit is shorter than the prologue, so this is not a stall.
- `ARENAVM_TRACE=m0-intro --arena-script-check` ends with no threads waiting, and its trace stops
  at 60 seconds, which suggests the level change was reached at about 60 to 65 seconds. It cues a
  camera; the commands it leaves for later are `allowmusicducking`, `nointermission` and
  `rendereffects`.
- Whether the `prologue` menu's moving text (`mwc_moveto`) and its skip button work in ArenaVM
  was not checked.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script, the
`prologue` menu, and the dialogue text under `loc/eng/`. No dialogue or script bodies are copied
here.
