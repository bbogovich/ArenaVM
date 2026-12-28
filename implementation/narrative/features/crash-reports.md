# Crash reports and the frame-time guard

## What

Since `22fdee4` a panic in the real game loop writes a crash report before the program ends:
`<home>/<game>/crash-<time>.txt` (for EF2, `~/Library/Application Support/ArenaVM/ef2/`, or under
`ARENAVM_HOME`), holding the panic, a backtrace and the debug dump's text as it stood up to a
second before. `ARENAVM_CRASH_AT=<seconds>` forces a panic at that time of play, to check the
report.

The same commit stops the panic that prompted it from recurring by the likely cause: the frame
time is clamped to 0 to 0.1 s, and turning (`turn_towards`) takes no negative or NaN step.

Before, a panic in the loop left only the terminal's message, if there was a terminal: one hand
test in `m2l2` at 99.8 s ended with "min > max" in an `f32` clamp and nothing else to go on.

## How

1. **The hook.** `run` (`Game::start`, `src/arena/viewer/startup.rs`) calls `crash::install` before the first level
   loads; the headless checks and `--arena-sweep` return before it, so only the real loop has
   it. The hook takes the default panic hook and sets its own, which:
    - captures a backtrace (`Backtrace::force_capture`, whatever `RUST_BACKTRACE` says);
    - takes the kept state with `try_lock`, as the panic may have come while it was being kept
      (`(none kept yet)` when there is none);
    - writes `ArenaVM <version> crashed in thread <name>: <panic>`, the backtrace and `state
      report, from up to a second before:` with the state, to `<home>/<game slug>/crash-<Unix
      seconds>.txt` (`savestate::home`, `games::active().slug`);
    - prints `Crash report saved: <path>` (or `Crash report failed: <error>`) to the error
      stream, then runs the default hook, which prints the panic as before;
    - on the main thread, ends the program with exit code 101: the loop runs inside the window's
      callbacks, which can't be unwound through.
2. **The state kept.** Each frame in which at least a second has passed (either way) since the
   last, `run` builds the full state report (`state_report(…, true)`, the text F8's dump writes)
   and hands it to `crash::keep`. The overlay and dump are unchanged
   ([developer overlay and debug dump](developer-overlay.md)).
3. **The test hook.** With `ARENAVM_CRASH_AT=<seconds>`, the loop panics with
   `ARENAVM_CRASH_AT: a crash asked for at <t> s of play` once the level's time of play reaches
   that many seconds.
4. **The frame-time guard.** Macroquad times frames by the wall clock (`SystemTime`), so a clock
   correction can make a frame's time negative. Every rate built on it (turning, leaning, zoom)
   then clamps with its bounds crossed, and Rust's `f32::clamp` panics on that or on NaN bounds.
   The loop's frame time is now `get_frame_time().clamp(0., 0.1)` (before, only the upper bound),
   and the overlay's frame time is never below 0. `turn_towards` takes `step.max(0.)`, so a
   negative or NaN step turns nothing.

```mermaid
flowchart TD
    I["run: crash::install"] --> L["each frame"]
    L --> K{"a second since the last?"}
    K -->|yes| S["state_report(full) → crash::keep"]
    K -->|no| C
    S --> C{"ARENAVM_CRASH_AT reached?"}
    C -->|yes| P["panic!"]
    C -->|no| L
    P --> H["hook: backtrace, kept state<br/>→ &lt;home&gt;/&lt;game&gt;/crash-&lt;time&gt;.txt"]
    H --> D["default hook prints the panic;<br/>exit 101 on the main thread"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/crash.rs` | `install`, `keep`, `write`; the kept state (`STATE`) |
| `src/arena/viewer/startup.rs`, `src/arena/viewer/report.rs`, `src/arena/viewer/input.rs` | `run`: `crash::install`, `ARENAVM_CRASH_AT` (`crash_at`), the state kept each second (`kept_at`), the frame time clamped (`real_dt`, `raw_ms`) |
| `src/arena/actors/mod.rs` | `turn_towards` (no negative or NaN step) |
| `src/arena/script/savestate.rs` | `home` (where the report goes) |

## Why

- **Evidence from hand tests.** The `m2l2` panic didn't come back when the drive was run again.
  A crash met by hand now leaves the panic, where it happened in the code, and the state of play
  around it, which is what the next investigation needs.
- **The dump's text, kept ahead of time.** Building the report inside the hook would mean reading
  the world from a panicking frame; a copy kept each second is consistent and cheap, at the cost
  of being up to a second old.
- **The frame time, not every clamp.** Of the clamps in `src/` whose bounds come from variables,
  those on the EF2 path take their bounds from the frame time; the Alice-side ones take theirs from
  fixed data and constants and were reviewed and left alone. Clamping the frame time at its source
  covers every rate built on it. The cause is likely, not proven: the panic wasn't reproduced.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_CRASH_AT=3 arenavm --data <discs> --map ent-training1 --frames N` | `Crash report saved: <home>/ef2/crash-<time>.txt`; the file holds the panic, a backtrace and the state report (checked at `22fdee4`) |
| Unit test `turning_takes_the_short_way_round` | Pass, including a step of -1 and of NaN turning nothing |
| The `m2l2` drive chained into `ent-deck8` and the weapons lesson | No panic (the original crash did not reproduce at `22fdee4`) |
| `scripts/check.sh` | Passes |

Known gaps: the `m2l2` panic's cause is likely, not established (`KNOWN_ISSUES.md`, "Reported by
hand testing"); a panic on another thread is reported but doesn't end the program by itself; the
state is up to a second old.
