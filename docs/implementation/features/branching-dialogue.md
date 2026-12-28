# Branching dialogue

## What

Conversations that give the player a choice run. A script's `branchdialog <name>` shows the
game's own choice screen (`branchdialog.urc`) with the question and one button per option; the
option the player picks runs its level thread, and the conversation goes on from there. The
level keeps running while the screen is up. For checks without hands, `ARENAVM_CHOICE=<n>`
answers every choice with option `n`.

## How

1. **Finding the choice.** `branchdialog` (an entity command, `commands/sound.rs`) calls
   `find_branch`, which reads every `dialog/*.blg` in the data and takes the first that defines
   the name (case-insensitive). The level's own name is not enough: visits to a deck share the
   deck's file. A name found nowhere prints `Branch dialog <name> isn't in the data` and the
   script goes on.
2. **The `.blg` format.** `parse_branches` reads `branchdialog <name> { question "<text>"
   option "<text>" <thread> … }` blocks, ignoring `//` comments. Texts are usually `$$Key$$`
   string-table keys. The result is a `Branch`: name, question, options as (text, thread).
3. **Waiting.** The `Branch` is left on `World::branch`. Nothing in the script waits on it; the
   option threads carry the conversation on.
4. **The screen.** Each frame, if a choice is waiting and no `branchdialog` screen is open, the
   game loop calls `Ui::push_choice`. It copies the game's `branchdialog` screen, writes the
   question on the `branchquestion` label, and for `branchoption1`, `branchoption2`, … sets each
   button's title to the option's text and its `serverthreadtorun` to the option's thread;
   buttons past the last option are dropped. The screen is marked as script-opened
   (`Ui::scripted`), so play is not paused. If the data has no such screen, option 1 is taken.
5. **Choosing.** A button press sends `serverthreadtorun <thread>`, and the game loop calls
   `World::run_thread`. Running any of the waiting choice's option threads clears
   `World::branch`, so the choice is made once.
6. **Without hands.** With `ARENAVM_CHOICE=<n>` the game loop calls `World::choose(n)` instead of
   showing the screen and prints `Choice n of <name>: <thread>`. The visit check always answers,
   with `ARENAVM_CHOICE` or option 1, and prints `<time> s  chooses n of <name>: <thread>`. `n`
   is clamped to the options there are.

```mermaid
sequenceDiagram
    participant S as level script
    participant W as World
    participant G as game loop
    participant U as Ui
    S->>W: branchdialog name
    W->>W: find_branch (dialog/*.blg) → World::branch
    alt ARENAVM_CHOICE set (or visit check)
        G->>W: choose(n) → start option n's thread
    else player
        G->>U: push_choice(question, options)
        U-->>G: serverthreadtorun thread (button)
        G->>W: run_thread(thread) → branch cleared
    end
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `Branch`, `parse_branches`, `World::branch`, `World::choose`, `World::run_thread` |
| `src/arena/script/commands/sound.rs` | `find_branch`; `branchdialog` |
| `src/arena/ui.rs` | `Ui::push_choice`; `Widget::server_thread` |
| `src/arena/viewer/events.rs`, `src/arena/viewer/menus.rs` | Showing the screen or answering with `ARENAVM_CHOICE`; `serverthreadtorun` |
| `src/arena/script/mod.rs` | `visit_level` answers choices |

## Why

- **The game's own screen and files.** The question, the options and the screen are all in the
  player's data; ArenaVM only fills the screen in, following the rule "engine, not game".
- **Search every `.blg`.** Choices are defined per deck or mission, not per map, so a level may
  use a choice from a file named for another level.
- **A choice is made by running its thread.** The button already says `serverthreadtorun`, so
  the ordinary path that runs a thread from the interface also clears the choice; there is no
  second route for the player's click.
- **Not paused.** Conversations go on around the screen in the game (**inferred** from the
  screen being opened by the level, like the credits' pages).
- **A waiting choice is saved** (since `33c204b`). `World::branch` is kept in the save
  (`Save::branch`); after loading, the game loop finds it set with no choice screen open and asks
  it again. Before, a save made while a choice waited loaded without it.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_waiting_choice_and_the_view_modes_are_saved` (`src/arena/script/savestate.rs`) | The choice survives a save written out and read back |
| Unit test `branch_dialogs_give_their_question_and_options_and_a_choice_clears_them` (`src/arena/script/world.rs`) | Question and options parsed, comments ignored; `choose(2)` runs the second thread; running an option's thread clears the choice |
| `arenavm --data <discs> --arena-visit-check ent-deck11` | A `chooses 1 of …` line, then the visit goes on |
| `ARENAVM_CHOICE=2 arenavm --data <discs> --arena-visit-check <map>` | Option 2's thread runs instead |
| `arenavm --data <discs> --map <map> --frames N --capture out.png` at a choice | The choice screen with the question and one button per option |
| Hand test: a conversation with a choice | Each answer runs its own reply, and the scene goes on |

Introduced in `ad04fa1` ("Run branching dialogue with the game's choice screen"). After 0.8.6.
