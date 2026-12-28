# Lean, holster and pause

## What

Since `cda5733` three more commands on the controls screen do something in play
([default controls](default-controls.md)):

| Command | Keys | What it does |
|---|---|---|
| `+leanleft`, `+leanright` | Q, E (held) | The eye moves 24 units to that side, as far as walls allow, and the view rolls 12 degrees, over 0.2 s; letting go brings it back. Shots leave from the leaned eye |
| `+holster` | H; d-pad down | The hands play `putaway` and go; pressed again, or when a weapon is chosen, they come back with `raise`. Nothing fires while holstered. A script's `$player.holster` does the same |
| `pause` | P | Stops the game where it is, with the game's `pausehud` sign, until pressed again. Not taken while a menu is open |

The lean figures, 24 units, 12 degrees and 0.2 s, are **assumed**: the data names the commands
and gives no figures. Holstering isn't kept in saves.

A new hook, `ARENAVM_PRESS`, presses bound commands at set times of the run, so these (and aim,
[aim and zoom](aim-zoom.md)) can be checked without hands.

Before, the keys were bound but nothing read them; the game menu was the only pause.

## How

1. **Lean.** Each frame `run` works out where the player is leaning, -1 (left) to 1 (right), from
   `+leanleft` and `+leanright` held (bindings or `ARENAVM_PRESS`), or 0 while flying, paused,
   frozen by a script or looking through a scene camera. `lean` moves towards it by at most
   `dt / LEAN_TIME` a frame. The side offset is the camera's right (forward × up) times `lean`
   times `LEAN_DISTANCE`, cut short where a 4-unit box swept from the eye (`shot_sweep`) meets a
   wall. The roll is `lean` times `LEAN_ANGLE`.
2. **Where the lean goes.** The offset is added to the eye the world is drawn from and to
   `Arsenal::eye`, so shots, the scan and the hands start there; the roll turns
   `Arsenal::rotation` (the hands) and the camera's up direction about the facing. The body
   doesn't move: collision and the feet are unchanged.
3. **Holster.** `+holster` pressed while the player can fight, or a script's `holster` to the
   player (`player_command`), turns `Arsenal::holstered` over. `tick_view` wants no hands while
   holstered, so the weapon's `putaway` plays and the hands go; when it is cleared the hands
   `raise` again. `Arsenal::choose`, which every way of choosing a weapon now goes through
   (number keys, next and previous, a script's `use`, a drive's `weapon`), clears it.
   `pull_trigger` fires nothing while holstered, the crosshair isn't drawn, a tricorder view mode
   ends and the zoom ends.
4. **Pause.** When no menu is open, `pause` pressed (or pressed by `ARENAVM_PRESS`) turns
   `game_paused` over. While it is set, `pausehud` is among the HUD screens shown, the frame's
   game time step is 0 (as when a menu is open), and the view is put back where it was after the
   mouse is read, so the player can't look round.
5. **`ARENAVM_PRESS`.** `Presses::from_env` reads `"seconds command [hold], …"`. `Presses::advance`
   runs on the frame's real time, not play time, so a pause pressed this way can be ended the
   same way. `pressed` is true in the frame a press's time is passed; `held` is true from its
   time for its hold (a moment if none is given). Since issue #19 it presses menu keys too, in the main menu as
   well ([testing](../testing.md)).

```mermaid
flowchart TD
    PR["ARENAVM_PRESS → Presses<br/>(real time)"] --> L & HO & PA
    LK["+leanleft / +leanright held"] --> L["lean eased over LEAN_TIME"]
    L --> OFF["side offset × LEAN_DISTANCE,<br/>cut by shot_sweep"]
    L --> ROLL["roll × LEAN_ANGLE"]
    OFF --> EYE["drawn eye; Arsenal::eye (shots)"]
    ROLL --> UP["camera up; Arsenal::rotation (hands)"]
    HK["+holster, $player.holster"] --> HO["Arsenal::holstered"]
    CH["Arsenal::choose (any weapon choice)"] -->|clears| HO
    HO --> TV["tick_view: putaway, hands gone;<br/>raise when cleared"]
    HO --> PT["pull_trigger: nothing fires"]
    PK["pause (no menu open)"] --> PA["game_paused"]
    PA --> PH["Ui::huds += pausehud"]
    PA --> DT["game time step 0; view held"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/viewer/player.rs`, `src/arena/viewer/input.rs`, `src/arena/viewer/step.rs`, `src/arena/viewer/checks.rs` | `run`: `lean`, `lean_offset`, `lean_roll`, `game_paused`, `pausehud`, `+holster`; `LEAN_DISTANCE` (24), `LEAN_ANGLE` (12), `LEAN_TIME` (0.2); `Presses` (`from_env`, `advance`, `pressed`, `held`) |
| `src/arena/script/arsenal.rs` | `Arsenal::holstered`, `Arsenal::choose`; `holster` in `player_command`; `tick_view`; `pull_trigger` |
| `src/collision.rs` | `World::shot_sweep`, which cuts the lean short at walls |

## Why

- **Assumed figures.** The data names the lean commands but not how far or how fast; 24 units,
  12 degrees and 0.2 s are ArenaVM's choice, marked **assumed** in the code and `ARENAVM.md`.
- **Cut short at walls.** Without the sweep the eye would lean through a wall and show what is
  behind it.
- **Shots from the leaned eye.** Leaning is for looking and firing round a corner; shots from the
  unleaned eye would hit the corner.
- **The player's own state machine isn't run.** `global/munro_torso.st` stops the phaser's and
  tricorder's held fire while leaning; ArenaVM doesn't run the player's state machine, so it
  doesn't (a known gap).
- **Holster through `choose`.** Choosing a weapon brings hands up in the game; sending every
  weapon choice through one function keeps that true for keys, scripts and drives alike.
- **Pause with the game's sign.** The data has a `pausehud` screen, so pause shows it rather than
  opening the game menu. It isn't taken while a menu is open, as menus already pause the game.
- **Press times on real time.** Hooks that count play time stop while paused; `ARENAVM_PRESS`
  counts the run's time so a check can pause and unpause.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_PRESS="2 +leanright 3" arenavm --data <discs> --map ent-training_weap1 --frames N --capture out.png`, captured at about 3 s | The view rolled to the right and moved aside; the hands rolled with it |
| `ARENAVM_GIVE=<weapon tiki> ARENAVM_PRESS="2 +holster, 5 +holster" ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map <map> --frames N` | `putaway` at 2 s, then no hands; `raise` at 5 s |
| `ARENAVM_PRESS="1 pause" ARENAVM_TRACE_FEET=1 arenavm --data <discs> --map <map> --frames N --capture out.png` | The `feet` lines' time held at 1.00 s from the press to the end; the pause sign in the capture |
| `ARENAVM_PRESS="1 pause, 3 pause"` with `ARENAVM_TRACE_FEET=1` | Play time stops at 1 s and runs again from 3 s of the run |
| In the app: Q and E, H, P | Lean, holster, pause as above |
| `scripts/check.sh` | Passes |

`cda5733` was checked on `ent-training_weap1` with the sniper rifle: a capture of lean right
(rolled and offset); `ARENAVM_TRACE_WEAPON` showing `putaway` at the holster press and `raise` at
the second; `ARENAVM_TRACE_FEET` showing play time held at 1.00 s for 262 frames after pause, with
the pause sign in the capture; and the gate. There is no unit test of lean, holster or pause.
