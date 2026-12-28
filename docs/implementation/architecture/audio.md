# Audio

Music, ambient sound, effects and speech, played from the player's own archives with `rodio`
(WAV and MP3 through Symphonia). No original DLL (such as the Miles sound system) is loaded. The
mixer is Looking Glass's; the arena path uses a subset of it. Plan phases:
[4 Walk](../implementation-plan/phase-4-walk.md) (music and ambient sound),
[6 Actors](../implementation-plan/phase-6-actors.md) (speech). Files:

| File | Role |
|---|---|
| `src/audio.rs` | `Audio`: playback, level loading (`load`), music cues and moods, positioned effects, speech, movement sounds, menu sounds |
| `src/audio/world.rs` | The state of sounds that follow mover clocks, filled by Alice's controllers |
| `src/audio/events.rs` | Sounds from the shared animation-event timeline (Alice) |
| `src/audio/acoustics.rs` | Obstruction and early reflections |
| `src/audio/reaction.rs` | One non-overlapping voice for the player's physical reactions |
| `src/games/alice/sound.rs` | What Alice declares to the mixer (`SOUNDS`), and what her fights and levels ask of it each frame |
| `src/games/alice/checks/audio_check.rs` | Audio and mover-clock regression checks over mounted assets (Alice) |

**Items.** Realizes A-GEN-005.

Since issue #2 the mixer names no game. What differs is the game's `audio::Sounds`, declared as
`Rules::sounds`: whether the level script names the soundtrack, maps that share a soundtrack,
sounds its archives hold under another name, the effects read with each level, the player
character's effects and cries (`audio::Body`), and effects and loops that play below their
recorded level. `Sounds::NONE`, which Elite Force II and the Quake 3 family declare, reads the
soundtrack from the script and has no body: a footstep, jump, landing or splash queues nothing.

## Architecture Overview

`Audio::load(assets, map name, map)` resets the mixer for a level and reads its sound
specification. Where `soundtrack_in_script` is set, the soundtrack is named in the level script: the
first `soundtrack "<file>"` line in `maps/<map>.scr` gives the `.mus` file whose cues map moods to
music files. Music starts in the `normal` mood. Door sounds (`sound_move`, `sound_stop` keys) are
cached at load, as are the effects the game's `preload` names.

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
    LP["World::loops (loopsound)"] -->|"each frame: LoopCue per entity"| LO["Audio::loops (positioned, looping)"]
    GL -->|"doors"| WE
    GL -->|"steps, jumps, landings"| MV["Audio::movement"]
    UI["menu sounds"] --> MS["menu_sound"]
    MO & WE & SO & MV & MS & LO --> R["rodio sinks"]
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

### Looping sounds from scripts

Since `360c147` a script's `loopsound <sound>` on an entity puts it in `World::loops` (entity →
sound path), and `stoploopsound` or `stopsound` removes it. Each frame the game loop turns every
loop whose entity still exists into a `LoopCue` (id `1000 +` the entity's index, the entity's
origin) and hands the list to `Audio::loops`, the looping voices Looking Glass already had: a
cue new this frame starts looping, a cue gone stops, and the voice follows its entity, a moving
lift's included. At most 32 play at once, all at one volume (0.6, **assumed**): the
command's volume and range arguments aren't used. Loops are saved. `stopsound` can't cut short a
one-shot sound already playing. Until `6eead51` a clip's own `loopsound` event (below) played
once; since then it loops too, as a second voice at the entity.

```mermaid
flowchart LR
    LS["script: loopsound"] --> WL["World::loops[entity] = path"]
    SL["stoploopsound / stopsound"] --> RM["remove"]
    WL --> GL["game loop: LoopCue { id: 1000 + entity, path, origin }"]
    GL --> AL["Audio::loops: start new, keep, stop missing"]
    WL --> SV["Save::loops"]
    CL["clip event: loopsound (6eead51)"] --> WC["World::clip_loops[entity] = path<br/>ended with its clip"]
    WC --> GC["game loop: LoopCue { id: CLIP_LOOP_IDS + entity }"]
    GC --> AL
```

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
clip comes round. Since `6eead51` a clip event's `loopsound` goes into `World::clip_loops` and
lasts while its clip plays (ended by `acting::end_clip_loop`; not saved, the clip starts it
again); the game loop makes it a `LoopCue` with id `CLIP_LOOP_IDS` (1,000,000) plus the entity,
apart from the entity's script loop. A `loopsound` in a projectile's or explosion's clip still
plays once (`fx::event_sound` resolves the file either way). A clip that hands on to itself goes
round without being left, so its `exit` sound waits (the tricorder's hum, then `tricord_stop`),
and an event numbered past a clip's last frame goes off at its end (**inferred**). Feature pages:
[weapon sounds](../features/weapon-sounds.md), [clip sounds and the tricorder's
scan](../features/clip-sounds.md).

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
| `Audio::loops`, `LoopCue` | `audio.rs` | Looping, positioned voices, given the full list each frame (inherited; used for script loops since `360c147`) |
| `World::loops` | `arena/script/world.rs` | Sounds entities loop until stopped |
| `World::clip_loops`, `CLIP_LOOP_IDS` | `arena/script/world.rs`, `arena/viewer/events.rs` | Clips' own loops, for as long as the clip plays (since `6eead51`) |
| `fx::event_sound`, `acting::end_clip_loop` | `arena/script/fx.rs`, `arena/script/acting.rs` | A `sound`/`loopsound` event's file; a clip loop ended with its clip (since `6eead51`) |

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
    pub fn loops(&mut self, assets: &mut Assets, cues: Vec<LoopCue>);   // the whole set, each frame
}
pub struct LoopCue { pub clock: Option<f32>, pub id: usize, pub path: &'static str, pub origin: Vec3 }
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
| Which effect sounds play, and where? | `ARENAVM_TRACE_SOUND=1` prints `sound <time> <path> at <x y z>` for each `Event::Sound` the loop plays, `dialog <time> <path> at <x y z>` for each line spoken (since `051c2d7`), and `loop <time> <path> at <x y z>` the first time a sound path loops in the run (since `360c147`). |
| A looping sound never stops | Is `stoploopsound` or `stopsound` sent to the same entity? `World::loops` holds one sound per entity. Removing the entity also ends it. |
| A sound alias plays nothing | `fx::alias`: is there an alias of that name, or numbered ones (`name1`, `name2`…)? A name without `/` and with no alias is dropped. |
| A loop outlives its clip, or restarts each cycle | Since `6eead51` `ARENAVM_TRACE_SOUND` prints `loop` as each loop starts and `loop end` as it ends; a clip whose `last anim` names itself should loop without being left (`Track::repeat`). |
| A held weapon's sound restarts | It should be on `entry` (once); `first` sounds repeat each cycle. |
| Known gaps | A script loop's volume and range aren't used (one level, assumed); `stopsound` can't cut short a one-shot sound; a `loopsound` in a projectile's or explosion's clip plays once; speech isn't positioned in the room. |
