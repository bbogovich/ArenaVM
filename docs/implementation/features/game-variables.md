# Game variables

## What

Script variables named `game.<name>` last the whole game: they travel with the player from level
to level and are kept in saves. Variables named `level.<name>`, or with no prefix, belong to the
level and start empty on each one. Scripts use them for story state that spans levels, such as
which visit to a hub level this is, or which branch of a mission was done.

## How

1. Every variable command (`setfloatvar`, `setstringvar`, `setvectorvar`, `getfloatvar`,
   `getstringvar`, `getvectorvar`, `removevar`, `doesvarexist`) goes through `World::vars`.
2. `World::vars` lower-cases and trims the name. A `game.` prefix selects `World::game_vars`, keyed
   by the rest of the name; otherwise `World::level_vars`, keyed by the name without any `level.`
   prefix. So `game.X`, `GAME.x` and `game.x` are one variable, and `level.y` and `y` are one.
3. A `get…var` of a name never set gives `0`, an empty string or a zero vector, as before.
4. **Level change**: `Carry::from` copies `game_vars` out of the old level's world; `Carry::apply`
   puts them into the new one, alongside the inventory.
5. **Saves**: `savestate::capture` writes both maps (`level_vars`, `game_vars`).
   `savestate::apply` clears `level_vars`, restores `game_vars`, and then sorts every entry of the
   saved `level_vars` through `World::vars`, so a save from before the split, which kept every
   variable in `level_vars` under its full name, lands in the right scope.
6. The overlay and dump (`World::report`) list game variables after level variables: eight in the
   overlay, all in the dump.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::vars`, `World::level_vars`, `World::game_vars`; the variable commands in `commands/values.rs`; `World::report` |
| `src/arena/script/savestate.rs` | `Save::game_vars` (`#[serde(default)]`), `capture`, `apply` |
| `src/arena/viewer/level.rs` | `Carry::from`, `Carry::apply` |
| `src/arena/script/mod.rs` | `visit_check` carries `game_vars` between levels with `ARENAVM_VISIT_LEVELS` |

## Why

- **The scripts decide the scope by name.** EF2's scripts already write `game.` and `level.`
  prefixes; honouring them needs no per-level code. Before `ce446af` every variable lived in one
  per-level map, so story state was lost at each level change and hub levels could not tell
  which visit they were on.
- **Old saves keep working.** `game_vars` defaults to empty when missing, and the name sort on
  load recovers the scopes; `VERSION` stayed at 1.
- **Carried like the inventory.** The same `Carry` that moves weapons and ammunition moves the
  variables, so a level change, a visit check that follows level changes, and a save all agree.

## How to test

| Test | Expect |
|---|---|
| Unit test `game_and_level_variables_have_their_own_scopes` (`src/arena/script/commands/values.rs`) | Prefixes and case select the right scope; a new world carrying `game_vars` sees them and not the level's |
| Unit test `game_variables_are_saved_and_old_saves_sort_theirs_by_name` (`src/arena/script/savestate.rs`) | Round trip keeps both scopes; an old save's variables are sorted by name |
| `ARENAVM_VISIT_LEVELS=3 arenavm --data <discs> --arena-visit-check ent-training1` | Follows the training chain, carrying game variables into each level |
| Hand test: F8 dump after a level change | `game variables:` lists what the previous level set |

Introduced in `ce446af` ("Game variables last the whole game"), after 0.8.6. See also
[saves](saves.md) and [spawn spots](spawn-spots.md).
