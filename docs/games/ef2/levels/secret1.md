# Secret map 1: the swamp shack (`secret1`)

| | |
|---|---|
| Part of | Bonus holodeck programs, unlocked from the main menu's Secrets page |
| Reached from | Main menu, Secrets, "Secret Map 1": enabled once `g_secretCount` is 10 or more (`loc/Eng/ui/menu_secrets.urc`) |
| Leads to | Back to the main menu: the script fires a level change with no map, then `disconnect` |
| Script | `maps/secret1.scr` |
| ArenaVM status | Ends: with `ARENAVM_VISIT_FIGHT=1 --arena-visit-check secret1` (staged) all five lurkers spawn and die, the objective completes and the level disconnects to the menu at 43 s (November 2026). Not hand-tested. |

## How it is reached

The main menu (`loc/Eng/ui/menu_main.urc`) shows a Secrets button once `g_secretCount` is 1 or
more. It opens the `secrets` menu, which lists six programs, each disabled until the count reaches
its threshold:

| Entry | Command | Needs `g_secretCount` |
|---|---|---|
| Secret Map 1 | `map secret1` | 10 |
| Secret Map 2 | `map secret2` | 20 |
| Secret Map 3 | `map ef2_minigame2` | 35 |
| Secret Map 4 | `map zoo1` | 45 |
| Secret Map 5 | `map secret3` | 60 |
| Secret Map 6 | `map testmorph` (the disc's file is `testMorph.bsp`) | 70 |

`global/game.cfg` sets `g_secretCount` to 0, and no script or menu file raises it, so the game
code keeps the count. The script data doesn't show what it counts; given the names and the
secrets-found figures on the objectives and level-exit screens, it appears to count secret areas
found (the maps have 81 `trigger_secret` entities in all). Not confirmed.

No script on the discs changes level to `secret1`. The map's start is an `info_player_start` named
`spawnSpotHoloDeck`, which suggests it was once meant to be entered from the Enterprise holodeck.

## What happens

A wooden shack in a swamp at night, in rain and fog, staged as a holodeck program: the grid fades
away at the start and back at the end. The player gets the phaser (STX), compression rifle, field
assault rifle and Romulan radiation gun, 200 of each ammunition type and 100 armour, with the field
assault rifle in hand. Only the plain view mode is allowed. Objective: `secretObjectiveS1`.

Five lurkers (`char/alien-type1a-lurker.tik`, scale 1.2) are spawned by scripted moments:

| Lurker | Set off by | What happens |
|---|---|---|
| `lurker1` | `triggerLurkerFromDeck`, then `lurkerBustUpDeck` | The porch deck bursts apart and the lurker leaps out from under it |
| `lurker2` | Using the downstairs door `downStairsDoor1`, then `lurkerJumpsUpFloors` | The door swings open, the lurker takes off, and later breaks through the cabin ceiling upstairs |
| `lurker3` | `triggerLurkerFromBehindBox` | Comes out from behind a box |
| `lurker4` | `triggerLurkerFrontDoor` | Crashes through the front door; `triggerKnockDownFrontDoor` knocks the door down |
| `lurker5` | Using the upstairs door `upStairsDoorPiece1` | Bursts through the door |

Each lurker is given `checkNumberOfLurkersDead` as its death thread. When the fifth dies, the
objective completes, the holodeck grid returns, and the script fires a `trigger_changelevel` with
an empty map and then sends `disconnect`.

Seven `trigger_multiple` volumes (`triggerCallLightning1`..`7`) set off lightning flashes with a
small earthquake; the upstairs lamp flickers on its own loop (`cycleUpStairsLighting`). A counter
door (`counterDoor`) can be opened with Use.

## Enemies

| Enemy | TIKI | Count |
|---|---|---|
| Lurker | `char/alien-type1a-lurker.tik` | 5, all spawned by the script |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| End | `checkNumberOfLurkersDead`, on the fifth death | Level change with no map, then `disconnect` |
| Map trigger | `trigger_changelevel` `trigger_endTraining` at (1504, 128, 64), above the start | No map set; it shares the name the script uses for its own changelevel |
| Secrets | None | |

## ArenaVM status

- `ARENAVM_VISIT_FIGHT=1 --arena-visit-check secret1` (November 2026, after the `killthread` command and use hooks in the check): the check uses the counter and both lurker doors, all five lurkers spawn and are killed, `secretObjectiveS1` completes at 31 s and the script disconnects to the menu at 43 s. The bullets below are from before.
- **Appears unable to end.** The script sets each lurker's death thread with the entity command
  `killthread`, which ArenaVM accepts and does nothing with (`src/arena/script/world.rs`); only a
  `killthread` key placed in the map runs on death. So the dead count wouldn't rise. Found by
  reading ArenaVM's source, not by a run.
- `--arena-visit-check secret1` (a staged check, not a play-through) shows `secretObjectiveS1`,
  sets off the deck, box, front-door and ceiling lurker triggers and the lightning triggers again
  and again, and stops at its 900-second limit with 6 triggers left and 7 threads waiting. Three
  are `globalCommon_OnUse` waits for the counter door and the two lurker doors, which the check
  doesn't use; the rest are lighting loops.
- `--arena-fight-check secret1` fired no shots: no lurker exists until a trigger spawns it.
- ArenaVM ignores a level change with an empty map, and its viewer acts on `disconnect`.
- ArenaVM's menu code doesn't read `cvarvisibility`, `cvarcheckdisable` or `g_secretCount`, so the
  Secrets page's gates aren't applied as written. How the page then behaves was not checked.
- Rain (`weather`) is not implemented.

## Sources

Read from the player's own data at run time: the map's entities, the level script, the main and
secrets menus under `loc/Eng/ui/`, `global/game.cfg`, and the objective text under `loc/eng/`. No
dialogue or script bodies are copied here.
