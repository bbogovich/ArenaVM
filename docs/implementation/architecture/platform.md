# Platform layer

The macOS port's platform layer, inherited from LookingGlass-Mac (the macOS fork of Looking
Glass that ArenaVM grew from) and extended for ArenaVM's apps. Every function is a no-op, or the
previous default, on other platforms, so the Windows code paths are unchanged. Upstream files call
only into this module. Plan phase: [0 Fork](../implementation-plan/phase-0-fork.md). Files:

| File | Role |
|---|---|
| `src/platform/mod.rs` | Working folder and data path at start-up; app-bundle detection; controller state; window size and focus; frame pacing; Caps Lock |
| `src/setup.rs` | The configured data folder (`private/data-path.txt`), whether it is complete (`Rules::data_ready`) and the replacing write of a private settings file |
| `src/platform/macos.rs` | Rust side of the Objective-C shim (`extern "C"` declarations) |
| `macos/shim/lg_platform.m` | Objective-C: GameController pads, display refresh rate, window size in pixels, Option and Caps Lock state, fullscreen changes, window focus, what full screen does with the Dock and menu bar |
| `build.rs` | Compiles the shim with `xcrun clang -fobjc-arc` into `liblg_platform.a`; links GameController, AppKit, Foundation |
| `macos/SetupHelper/` | The set-up window for every game (Swift, `ArenaVMSetup`; since issue #30) |
| `macos/icon/make_icon.swift` | App icon generator (Looking Glass's app) |

**Items.** Realizes the platform part of A-GEN-006; implements R-GEN-005 (C5) with M-GEN-003, and R-GEN-009.

## Architecture Overview

### Start-up

```mermaid
flowchart TD
    A["platform::init_working_dir"] --> B{"Contents/Resources/game-id.txt<br/>beside the executable?"}
    B -->|"yes: arena_bundle"| C["cd ~/Library/Application Support/ArenaVM/<game><br/>(or ARENAVM_HOME)"]
    C --> D{"Resources/game-data/base?"}
    D -->|yes| E["write its path to private/data-path.txt"]
    D -->|"no, plain launch, nothing<br/>configured or Option held"| F["ask_for_game: the set-up window"]
    B -->|no| G{"ARENAVM_HOME or LOOKING_GLASS_HOME,<br/>or inside any .app?"}
    G -->|yes| H["cd there (Looking Glass's app:<br/>~/Library/Application Support/ArenaVM)"]
    G -->|no| I["keep the current folder"]
    H & I --> J["create private/"]
    J --> K{"Looking Glass app, plain launch,<br/>no data or Option held?"}
    K -->|yes| L["ask_for_game"]
```

### Data flow: input and window

```mermaid
flowchart LR
    GC["GameController.framework"] --> SH["lg_pad_state"] --> PS["PadState (XInput layout)"] --> IN["input.rs"]
    NS["NSWindow / NSEvent"] --> FO["lg_window_focused"] --> IN
    NS --> CL["lg_caps_lock_on"] --> OV["developer overlay"]
    DR["display refresh"] --> PF["pace_frame"]
    MN["menu resolution"] --> SW["set_window_size → lg_set_window_pixels"]
    FS["Cmd+Return / green button"] --> SF["sync_fullscreen"]
```

## The Dock and the menu bar in full screen

Ordinary macOS full screen auto-hides both, and shows one when the mouse is pushed at its edge.
While a game holds the pointer they are hidden outright (R-GEN-009, since issue #40).

```mermaid
flowchart TD
    G["background::grab_pointer"] --> H["platform::pointer_held → lg_set_pointer_held"]
    H --> A["set NSApp.presentationOptions"]
    E["enter or leave full screen, app activated"] --> A
    D["window:willUseFullScreenPresentationOptions:"] --> P["lg_presentation(full screen, held)"]
    A --> P
```

| State | `presentationOptions` |
|---|---|
| Window | default |
| Full screen, pointer held | FullScreen, HideDock, HideMenuBar |
| Full screen, pointer free (menus) | FullScreen, AutoHideDock, AutoHideMenuBar |

- miniquad's `RenderWindowDelegate` has no presentation method; the shim adds it and sets the
  delegate again. The delegate is only asked on the way in, so later changes go through
  `NSApp.presentationOptions`.
- AppKit raises an exception for some combinations (a hidden menu bar needs a hidden Dock); the
  shim catches and logs a refusal.
- macOS drops an app's presentation options when it is not active or has ended, so Cmd+Tab,
  quitting and a crash need no code.
- A background run holds no pointer and never asks for hidden.
- miniquad 0.4.8, on taking the pointer, first moves it to a point worked out from the window's
  frame in a way that lands below the bottom of the screen in full screen. That is left as it is.

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| `ARENAVM_BACKGROUND` keeps a test run's window off the screen and its hands off the pointer (`src/background.rs`) | [Testing](../testing.md#running-the-game-without-its-window) |

## The set-up window

One window covers every game (issue #30). The engine answers it, and it names no game itself.

| Command | Answer |
|---|---|
| `--setup-games` | Each package's `LISTING` (`games::LISTINGS`): name, how much is playable, shop page or the words for not on sale, whether there is a download |
| `--setup-folder [folder]` | What the folder, or the remembered one, holds: told by `games::detect` and then the package's own `check`; a reason when it can't be used. Writes nothing |
| `--setup-info`, `--check-data`, `--setup-data`, `--set-language` | Alice's set-up commands: her download, its question, her archive and languages |

On Play the window writes the folder to the `--result` file; the engine checks it again and saves it to
`private/data-path.txt`. Quit writes nothing and the start ends with "No game folder was chosen.".
`ArenaVMSetup --render <png> [--folder <folder>]` draws the window into an image without showing it
(run it with `ARENAVM_ENGINE` and `ARENAVM_HOME` set).

## Key Symbols

| Symbol | Role |
|---|---|
| `init_working_dir` | Working folder, `private/`, bundled data, the set-up window |
| `arena_bundle` | ArenaVM app detection; per-game folder; data path or set-up |
| `use_bundled_data`, `bundle_home` | Looking Glass app paths |
| `ask_for_game` | Opens `Contents/Helpers/ArenaVM Setup.app --result <file>`, waits, and remembers the folder it was left with (`setup::remember`) |
| `PadState`, `pad_state` | Controller state in XInput's layout |
| `set_window_size`, `sync_fullscreen`, `window_focused` | Window |
| `pointer_held` | The pointer was taken or let go; called only by `src/background.rs` |
| `pace_frame` | Steady frame deadlines at the display rate (`LOOKING_GLASS_FPS` overrides; `0` disables) |
| `caps_lock_on` | Caps Lock *state*, not whether it's held; off where unknown |

## API Reference

```rust
pub fn init_working_dir() -> anyhow::Result<()>;
pub fn pad_state(index: u32) -> Option<PadState>;
pub fn set_window_size(width: u32, height: u32);
pub fn sync_fullscreen(prefs: &mut Preferences) -> bool;
pub fn pace_frame();
pub fn pointer_held(held: bool);
pub fn caps_lock_on() -> bool;
pub fn window_focused() -> bool;
```

## Debugging

| Symptom | Check |
|---|---|
| The app opens the set-up window | It has no bundled data and `private/data-path.txt` under its game folder names nothing that exists. |
| Saves land somewhere unexpected | `ARENAVM_HOME` changes both the working folder (in an app) and `savestate::home`. |
| The Dock or menu bar slides in while playing full screen | Console shows `full screen presentation refused`; the pointer was taken other than through `background::grab_pointer`. |
| Controller not seen | The overlay shows "Controller connected/disconnected" notices; pads come through `lg_pad_state`. |
| The `--no-data` app | The set-up window has been drawn to an image (`--render`) but not yet used by hand. |
| Windows | Not compiled or run since the fork. |
