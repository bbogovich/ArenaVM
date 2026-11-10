# Audio

Music, ambient sound, effects and speech, played from the player's own archives with `rodio`
(WAV and MP3 through Symphonia). No original DLL (such as the Miles sound system) is loaded. The
mixer is Looking Glass's; the arena path uses a subset of it. Plan phases:
[4 Walk](../implementation-plan/phase-4-walk.md) (music and ambient sound),
[6 Actors](../implementation-plan/phase-6-actors.md) (speech). Files:

| File | Role |
|---|---|
| `src/audio.rs` | `Audio`: playback, level loading (`load`), music cues and moods, positioned effects, speech, movement sounds, menu sounds |
| `src/audio/world.rs` | Sounds that follow mover clocks (used by Alice's controllers) |
| `src/audio/events.rs` | Sounds from the shared animation-event timeline (Alice) |
| `src/audio/acoustics.rs` | Obstruction and early reflections |
| `src/audio/reaction.rs` | One non-overlapping voice for Alice's physical reactions |
| `src/audio/regression.rs` | Audio regression checks over mounted assets (Alice) |

## Architecture Overview

`Audio::load(assets, map name, map)` resets the mixer for a level and reads its sound
specification. For games other than Alice, the soundtrack is named in the level script: the
first `soundtrack "<file>"` line in `maps/<map>.scr` gives the `.mus` file whose cues map moods to
music files. Music starts in the `normal` mood. Door sounds (`sound_move`, `sound_stop` keys) are
cached at load. The Alice-only effect sets are skipped for other games.

### Data flow

```mermaid
flowchart LR
    SCR["maps/<map>.scr<br/>soundtrack line"] --> MUS[".mus cues: mood → file, loop, fade"]
    MUS --> MO["Audio::mood(name)"]
    ENT["map entities<br/>sound_move, sound_stop"] --> CA["clip cache"]
    EV["World events"] --> GL["game loop"]
    GL -->|"Event::Music(mood)"| MO
    GL -->|"Event::Sound(path, origin)"| WE["world_effect_at (positioned)"]
    GL -->|"Event::Dialog(path)"| SO["speak_over (not positioned)"]
    GL -->|"Event::StopVoices"| ST["stop_over"]
    GL -->|"doors"| WE
    GL -->|"steps, jumps, landings"| MV["Audio::movement"]
    UI["menu sounds"] --> MS["menu_sound"]
    MO & WE & SO & MV & MS --> R["rodio sinks"]
```

### Logic flow: a spoken line

```mermaid
flowchart TD
    A["script: playdialog / say"] --> B["World pushes Event::Dialog(path)"]
    B --> C["game loop: subtitles.show(.dlg text)"]
    C --> D{"same line within 0.25 s?<br/>(said once for the face, once for the sound)"}
    D -->|yes| E["skip the sound"]
    D -->|no| F["audio.speak_over(path)"]
    F --> G["new sink over any other speech"]
```

Dialogue paths name a language-neutral `localization/` folder; `world::sound_path` strips it and
the VFS finds the file under `loc/eng/` ([assets](assets.md)). Sound lengths for waits come from
file headers (`world::sound_length`) without decoding.

Leaving to the main menu silences the level's music (`Audio::silence`) and speech.

### Sounds from definitions

Clip events on characters, props, weapons' hands, projectiles and explosions become
`Event::Sound` through `fx::sound_event` (`src/arena/script/fx.rs`, since `17f8def`):

```mermaid
flowchart LR
    CE["clip event sound / loopsound<br/>(acting::apply_event)"] --> SE["fx::sound_event"]
    BU["projectile hits → fx::burst<br/>(explosion definition's idle clip start)"] --> SE
    SE --> AL["fx::alias: alias → random entry;<br/>name + digits → random entry; path"]
    AL --> EV["Event::Sound(sound_path, origin)"]
    EV --> TR["ARENAVM_TRACE_SOUND: print"]
    EV --> WE["Audio::world_effect_at"]
```

`entry` sounds go off once as a clip is entered, `first` and `start` ones each time a looping
clip comes round. A `loopsound` plays once, and `stopsound` does nothing. Feature page:
[weapon sounds](../features/weapon-sounds.md).

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `Audio` | `audio.rs` | The mixer |
| `Audio::new`, `load`, `silence`, `update`, `prepare` | `audio.rs` | Life cycle and per-frame update |
| `Audio::mood` | `audio.rs` | Switch the music cue, with a fade |
| `Audio::world_effect_at`, `world_effect` | `audio.rs` | Effects, positioned or not |
| `Audio::speak_over`, `stop_over` | `audio.rs` | Speech over other speech |
| `Audio::movement` | `audio.rs` | Footsteps, jumps, landings |
| `Audio::menu_sound` | `audio.rs` | Interface sounds |
| `level_spec` | `audio.rs` | Soundtrack and speakers for a level |
| `world::sound_path`, `world::sound_length` | `arena/script/world.rs` | Dialogue paths; lengths from headers |
| `fx::sound_event`, `fx::alias`, `fx::burst` | `arena/script/fx.rs` | Clip sounds; alias with numbered variants; an explosion's sounds |

## API Reference

```rust
impl Audio {
    pub fn new(disabled: bool, capture: Option<PathBuf>) -> Self;
    pub fn load(&mut self, assets: &mut Assets, name: &str, map: &Bsp);
    pub fn mood(&mut self, assets: &mut Assets, name: &str) -> Result<()>;
    pub fn world_effect_at(&mut self, path: &str, origin: Vec3);
    pub fn speak_over(&mut self, assets: &mut Assets, path: &str);
    pub fn stop_over(&mut self);
    pub fn silence(&mut self);
}
// arena/script/fx.rs
pub fn sound_event(world: &mut World, aliases: &BTreeMap<String, Vec<String>>, event: &ClipEvent, at: Vec3);
pub fn alias(aliases: &BTreeMap<String, Vec<String>>, name: &str) -> Option<String>;   // None: no file
```

## Debugging

| Symptom | Check |
|---|---|
| No music in a level | Does `maps/<map>.scr` have a `soundtrack` line, and does its `.mus` file exist? The console prints `Music <mood>: <file>` on each change. |
| No sound at all | `--no-audio` or `--frames` turn audio off. "Some level audio could not be loaded" is printed with the cause. |
| A line plays twice | Lines said twice within 0.25 s play once; a longer gap plays both. |
| Which effect sounds play, and where? | `ARENAVM_TRACE_SOUND=1` prints `sound <time> <path> at <x y z>` for each `Event::Sound` the loop plays. |
| A sound alias plays nothing | `fx::alias`: is there an alias of that name, or numbered ones (`name1`, `name2`…)? A name without `/` and with no alias is dropped. |
| A held weapon's sound restarts | It should be on `entry` (once); `first` sounds repeat each cycle. |
| Known gaps | Sounds don't loop yet (a `loopsound` plays once); `stopsound` does nothing; speech isn't positioned in the room. |
