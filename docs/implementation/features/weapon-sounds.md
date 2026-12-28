# Weapon sounds

## What

Since `17f8def` weapons, projectiles and explosions play the sounds their definitions give, at the
right moments:

- a clip's `entry` sound plays once, as the clip is entered, not again each time a looping clip
  comes round (`first` and `start` sounds still play every cycle);
- a `loopsound` plays, once (sounds didn't loop yet; since `6eead51` a clip's `loopsound` loops
  while its clip plays, and only a projectile's or explosion's plays once: see
  [clip sounds and the tricorder's scan](clip-sounds.md));
- a sound alias with no entry of its own picks at random among the aliases that add a number to
  its name (`snd_wrist` among `snd_wrist1` to `snd_wrist3`);
- a projectile going off plays what its explosion definition plays as it starts.

Before, `entry` sounds were treated as `first` and replayed on every cycle, so a held phaser
restarted its firing sound about ten times a second; `loopsound` was ignored; numbered aliases
found nothing; and every projectile exploded with one fixed file.

## How

1. **When.** `rig::sections` reads `entry` as `When::Entry`; `Track::advance` lets it go off only
   on the clip's first frame. `first` and `start` stay `When::First`.
2. **Which file.** `acting::clip_events::apply_event` hands `sound` and `loopsound` to `fx::sound_event`, which
   asks `fx::alias` for the file and pushes `Event::Sound` at the entity's origin. `alias` takes,
   in order: a random entry of the alias of that name; a random entry among the aliases whose
   names are that name followed only by digits; the name itself if it is a path (contains `/`);
   otherwise nothing. `stopsound` is not a sound event any more and does nothing.
3. **Explosions.** `read_round` keeps the projectile's explosion definition (`Round::explosion`,
   its path completed by `fx::model_path`). When the projectile hits, `tick_flying` calls
   `fx::burst`, which reads the definition once (`fx::model`, cached in `Fx::models`), takes its
   `idle` clip (or its first), and runs the events at the clip's start (`first`, `entry`, frame
   0): sounds through `sound_event`, and the effects of [weapon effects](weapon-effects.md).
4. **Playing.** The game loop plays each `Event::Sound` positioned (`Audio::world_effect_at`).
   With `ARENAVM_TRACE_SOUND` set it first prints `sound <time> <path> at <x> <y> <z>`.

```mermaid
flowchart TD
    C["clip event sound / loopsound<br/>(entry: once; first, start: each cycle)"] --> SE["fx::sound_event"]
    X["projectile hits → tick_flying"] --> BU["fx::burst(explosion definition)<br/>start of its idle clip"]
    BU --> SE
    SE --> AL{"fx::alias"}
    AL -->|"alias"| R1["random entry"]
    AL -->|"numbered aliases"| R2["random entry among name + digits"]
    AL -->|"contains /"| R3["the path"]
    AL -->|"none"| N["nothing"]
    R1 & R2 & R3 --> EV["Event::Sound(sound_path, origin)"]
    EV --> TR["ARENAVM_TRACE_SOUND line"]
    EV --> AU["Audio::world_effect_at"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/fx.rs` | `alias`, `sound_event`, `burst`, `model`, `model_path`, `Fx::models` |
| `src/arena/actors/rig.rs` | `When::Entry`; `sections` |
| `src/arena/actors/mod.rs` | `Track::advance` |
| `src/arena/script/acting/clip_events.rs` | `apply_event`: `sound`, `loopsound` |
| `src/arena/script/arsenal.rs` | `Round::explosion`, `read_round`, `tick_flying` |
| `src/arena/viewer/events.rs`, `src/arena/viewer/checks.rs` | `ARENAVM_TRACE_SOUND` in `run` |

## Why

- **`entry` once.** The definitions put the sound that starts with a held clip, such as a beam's
  firing sound, on `entry`, and the sound for each shot on `first` or a frame. Playing `entry`
  each cycle restarted the held sound. That `entry` means once per clip is **inferred** from how
  the definitions use it ([deviations](../deviations/index.md#inferred-behaviours-not-deviations-but-not-confirmed)).
- **Numbered aliases.** Definitions give variants of a sound as numbered aliases and name the
  family without a number; picking among them is how the variety is meant to be heard
  (**inferred**).
- **Explosions from their definitions.** The explosion definition already names its sound and
  debris, so reading it replaces the one fixed file and serves both sounds and effects.
- **`loopsound` once.** The mixer had no looping effects then; playing the sound once was closer
  than silence. Script loops followed in `360c147`, and clips' own loops in `6eead51`.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_TRACE_SOUND=1 ARENAVM_GOD=1 ARENAVM_GIVE=<phaser .tik>,<compression rifle .tik> ARENAVM_SWITCH=7 ARENAVM_FIRE=1 arenavm --data <discs> --map ent-training_weap1 --frames N` | The phaser's raise sound, one firing sound while it is held, its stop and put-away sounds at the switch; then one compression rifle firing sound per shot and a reload sound |
| The same with `ARENAVM_FIRE=2` on the compression rifle | Its projectiles explode with the sound their explosion definition names |
| `cargo test --release an_alias_with_no_entry_picks_among_its_numbered_ones` | Passes (`src/arena/script/fx.rs`) |
| `scripts/check.sh` | Passes |

`17f8def` was checked with the sound trace as above.

Known gaps (`ARENAVM.md`): a `loopsound` in a projectile's or explosion's clip plays once;
`stopsound` can't cut short a one-shot sound; speech isn't positioned in the room.
