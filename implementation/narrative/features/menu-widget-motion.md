# Moving menu widgets and captions over script screens

## What

Two faults in `m0-intro`'s prologue, found by hand-testing 0.9.4, were fixed in `5fd1a84` (merged
in `bbf1629`):

- **`mwc_setposition`.** The `prologue` menu's `showcommand` places its two scrolling labels with
  `globalwidgetcommand <name> mwc_setposition 0 416` and `… 0 550` before they move up to 75 and
  209 over 54 s (`mwc_moveto`). The command was ignored, so both labels started from their own
  rectangles at the top and slid down at different speeds over each other, and the first page's
  opening lines peeked out under the top black bar. Now a widget's moves start from where
  `mwc_setposition` put it, and the two pages scroll up together, 134 units apart, from behind
  the bottom bar. The bars (0 to 64 and 416 to 480) are the menu's own widgets.
- **No captions over a script's screen** (**assumed**). Picard's three prologue lines have
  subtitles in `m0-intro.dlg` that repeat the scrolling paragraphs, and were drawn over the scroll
  as a static layer. Spoken lines are no longer captioned while a screen a level script opened is
  up. They keep their time, and show again if they outlast the screen.

The prologue's skip button was not checked.

## How

1. **Placing.** `Ui::run` takes `globalwidgetcommand <name> mwc_setposition x y` and records the
   place and the time in `Ui::placed` (by lower-case widget name). Opening a menu clears its
   widgets' places.
2. **Moving.** When a menu is drawn, a widget with a place moves by `moved(w, place, since)` with
   `since` counted from the later of the place's time and the menu's opening; others move from
   their own rectangle since the menu opened. Each `mwc_moveto` takes the widget from where the
   last left it over its time; a move of no time jumps.
3. **Captions.** `run` (`Game::draw_interface`, `src/arena/viewer/hud.rs`) draws the subtitles only when no menu on the stack
   is one a level script opened (`Ui::scripted`).

## Where

| File | Symbols |
|---|---|
| `src/arena/ui.rs` | `Ui::placed`, `mwc_setposition` in `Ui::run`, `moved(w, start, since)`, `Ui::scripted`; test `a_widget_set_somewhere_moves_on_from_there` |
| `src/arena/viewer/hud.rs` | `run`: `subtitles.draw` skipped while a script-opened screen is up |

## Why

- **Read from the menu.** The prologue's own `showcommand` places the labels before moving them;
  the command's name and arguments say what it does, so honouring it needed no guess.
- **Captions assumed off.** The game's menus have no subtitle option, and a screen a script opens
  (the prologue's pages, a conversation's question) shows its own words, so captions over it only
  repeat them. Whether the original hides them this way isn't in the data.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_widget_set_somewhere_moves_on_from_there` (`ui.rs`) | Pass: from (0, 416) the widget is at 245.5 half way through a 54 s move to 75, and at 75 after it; without a place it starts from its rectangle |
| `arenavm --data <discs> --map m0-intro` (or the training chain into it), by eye | The two pages scroll up together from behind the bottom bar; no captions over them |
| `scripts/check.sh` | Should pass (its visit step covers `m0-intro`); `5fd1a84` records its unit test, not a gate run |

See [menus and settings](menus-settings.md) and [interface](../architecture/ui.md).
