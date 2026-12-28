# ArenaVM design

How a person uses what is ArenaVM's own: starting on their own copy, the list of maps, looking into a map, the
command line, and what ArenaVM adds to the games it runs. The games' own menus and screens are theirs.

## Scope

### UXD-1 Screens drawn from game data are not designed here { #uxd-1 }

The scope of this design.

| | Statement |
|---|---|
| D1 | A screen whose layout, words and pictures come from the player's game data has no screen item. For Elite Force II these are the main, new game, game, options, controls, video, audio, load, save, mission failure, credits, secrets and training screens, their prompts, the loading screens, the HUDs, conversation choices and the tricorder's puzzle screens. |
| D2 | What ArenaVM adds to them, or draws over the game itself, has screen items. |
| Y1 | They are the original game's design, read from its files at run time; ArenaVM reproduces them and ships none of them. `docs/games/ef2/MENUS.md` on the code branch says which work. |
| A1 | rejected: an item and a mockup for each such screen — it would copy a rights holder's design into a public repository and drift from the data. |

## Known gaps

### UXQ-1 Alice's interface is not designed here { #uxq-1 }

Recorded so that the missing screens are a known gap, not an oversight.

| | Statement |
|---|---|
| Q1 | Should Alice's menus, setup and screens have design items? |
| R1 | A recorded gap: her interface is Looking Glass's own, kept as it came in her package, and is not described in this tier. It would be designed here only for something ArenaVM adds to it. |
