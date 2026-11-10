# Credits (`credits`)

| | |
|---|---|
| Part of | [Mission 12](mission-12.md), the ending, 2 of 2 |
| Reached from | [`m12-end`](m12-end.md) (`map credits` from its script), or the Credits button on the main menu (`menu_main.urc` runs `map credits`) |
| Leads to | Nothing: the script ends with the console command `disconnect` |
| Script | `maps/credits.scr` |
| ArenaVM status | Runs to its end: the visit check sees every page and the `disconnect` back to the menu at 267 s (November 2026). Not watched through by hand. |

## What happens

A small map, a box with a rotating sky model (`skydome`, `sky/sky_brecha-rift.tik`), seen from a
camera on a spline path (`pathCinematicIntro_TempExterior`). Over it, the script:

1. Fades in, pushes the background menu `credits-bkg` and shows the mouse.
2. Shows 29 credits pages one after another (`credits-leads-left` to `credits-LEG-left`), each for
   8 seconds with a 1-second gap, about 4.5 minutes in all. The pages are `.urc` menus in
   `loc/Eng/ui/`.
3. `exitRoutine` closes the menus, fades out and sends `disconnect`.

A few page names in the script differ in case from the files (`credits-ATVI-GM-Right` against
`credits-ATVI-GM-right.urc`, and two more); ArenaVM lowercases asset names when looking them up,
so this should not matter.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Picard | `char/starfleet_picard.tik` | Placed, but the script never uses him; the trace shows him hidden |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| End | `exitRoutine` | `disconnect`; in ArenaVM's window this leaves the level (read from `src/arena/viewer.rs`) |
| `trigger_changelevel` | `triggerChangeLevel0` at (-1600, -6336, -448), no `map` key | Not used by the script |

## ArenaVM status

- November 2026: the visit check counts each command the script sends as progress and a
  `stuffcmd disconnect` as the exit; it reaches the disconnect at 267 s. The notes below are from
  before.
- `--arena-visit-check credits` (a staged check that moves the player trigger to trigger, not a
  play-through): there are no triggers to visit; it stops at 45 s, its limit with nothing
  happening, while `cinematicMain` is still waiting between pages. That is expected for a
  4.5-minute sequence.
- `pushmenu`, `showmenu` and `popmenu` from scripts are handled by ArenaVM's menu code; the
  credits pages were not looked at in the window.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the menu
files under `loc/eng/ui/`. No credits text or script bodies are copied here.
