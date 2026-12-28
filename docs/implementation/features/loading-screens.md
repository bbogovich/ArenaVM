# Loading screens

## What

Since `0404192`, the level's loading screen is shown while it loads, at the start, on a level
change and when a save is loaded. Before, levels loaded behind a black screen and the game's
`menu_loading-*.urc` screens were never used.

## How

1. **Choosing the screen.** The screens are named `loading-<part of the map name>`
   (`loading-M5`, `loading-ent`, `loading-secret`). Which one a map gets is in the game code, so
   `Ui::loading_screen` (**inferred**) drops any `$spot`, lower-cases the name and tries, in
   order:
    - the whole name;
    - the part before the first `-`, then that part cut ever shorter: trailing letters after a
      digit (`m5l1a` → `m5l1`), then from an `l` that follows a digit (`m5l1` → `m5`), then
      trailing digits (`secret1` → `secret`, and `m5` → `m`), until nothing changes;
    - plain `loading`.

    The first that `Ui::menu` finds wins.
2. **Showing it.** `show_loading` in `viewer/level.rs` clears to black, draws that screen alone
   (`Ui::draw_screen`) and ends the frame, so it is on screen while `load_level` runs. It is
   called before each of the four `load_level` calls in `run`: the first level, a save loaded
   during play (a load screen or quick load), a save chosen on the main menu after leaving a
   level, and a level change (a new map chosen from the main menu goes through the level-change
   path).

```mermaid
flowchart TD
    M["map name (m5l1a-drull_ruins1)"] --> T["tries: m5l1a-drull_ruins1,<br/>m5l1a, m5l1, m5, m"]
    T --> F{"Ui::menu(loading- + try)?"}
    F -->|found| S["show_loading: clear, draw_screen, next_frame"]
    F -->|none| D["Ui::menu(loading)"]
    D --> S
    S --> L["load_level"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/ui.rs` | `Ui::loading_screen`, `Ui::draw_screen` |
| `src/arena/viewer/level.rs`, `src/arena/viewer/startup.rs`, `src/arena/viewer/saves.rs` | `show_loading`; its four calls in `run` |

## Why

- **The game's own screens.** Loading screens are game content and the data has them; showing
  them replaces a black window with what the player would have seen.
- **Shortening the name is a guess.** The real table is in the game code, which is never read.
  The screens' names are prefixes of the map names, so cutting the name shorter finds most of
  them. This is an **inferred** behaviour, listed under
  [deviations](../deviations/index.md#inferred-behaviours-not-deviations-but-not-confirmed).
  Known misses, noted in `MENUS.md`: the training levels get `loading-ent`, and `m6-exterior` gets
  `loading-m6` rather than `loading-M6ext`.
- **One frame is enough.** Loading blocks the loop, so the screen drawn in the frame before it
  stays up until the level's first frame.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --map m5l1a-drull_ruins1` | The Mission 5 loading page before the level appears |
| `arenavm --data <discs> --map secret1` | The Secret Maps loading page |
| Load a save from the menu; walk into a level exit | The new level's loading page while it loads |
| `scripts/check.sh` | Passes |

There is no unit test or hook for the loading screen; `0404192` was checked with captures taken
through a temporary hook that was not kept.
