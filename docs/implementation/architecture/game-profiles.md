# Game profiles

A profile records what a game *is*, as far as the engine has to know: body sizes, speeds, falling
damage. It never records what happens in a game; levels, story and characters come only from the
player's data. Plan phase: [0 Fork](../implementation-plan/phase-0-fork.md). Files:
`src/games/mod.rs`, with each game's profile in its own folder (`src/games/alice/mod.rs`,
`src/games/ef1/mod.rs`, `src/games/ef2/mod.rs`). Feature page: [per-game profiles](../features/game-profiles.md).

**Items.** Realizes A-GEN-001, A-EF2-001 and A-EF-001; implements R-GEN-001, R-GEN-002 and R-EF-001 (C3), keeping behaviour (R-GEN-003).

## Architecture Overview

The first map in the data decides the game, from its first four bytes; the stock
format's `IBSP` is Elite Force's when the data holds compiled level scripts (`real_scripts/*.ibi`). The profile is set once,
in a process-wide `OnceLock`, and read with `games::active()`. Until it is set, `active()` returns
Alice's profile, so the inherited Alice code runs exactly as before without ever calling it.

### Data flow

```mermaid
flowchart LR
    A["Assets"] --> N["first name matching maps/*.bsp"]
    N --> R["read 4 bytes"]
    R -->|FAKK| AL["ALICE"]
    R -->|"EF2!"| EF["EF2"]
    R -->|IBSP| S{"real_scripts/*.ibi?"}
    S -->|yes| E1["EF1"]
    S -->|no| Q3["Q3"]
    R -->|other| X["error"]
    AL & EF & E1 & Q3 --> ACT["activate → ACTIVE (OnceLock)"]
    ACT --> U["games::active() in movement.rs, collision.rs,<br/>render.rs, audio.rs, tan.rs, decorations.rs,<br/>environment.rs and src/arena/"]
```

### Logic flow

```mermaid
flowchart TD
    C["arena::command"] --> D["games::detect"]
    D --> E{"Alice and not --extract?"}
    E -->|yes| F["return false: Looking Glass path<br/>(profile never activated)"]
    E -->|no| G["games::activate(profile)"]
    G --> H["arena path"]
```

### The profiles

| Field | Alice | EF2 | Elite Force | Quake 3 family |
|---|---|---|---|---|
| `id` | `GameId::Alice` | `GameId::EliteForce2` | `GameId::EliteForce` | `GameId::Quake3Family` |
| `slug` | `alice` | `ef2` | `ef` | `q3` |
| `walk_speed` | 104 (`movement::WALK_SPEED`) | 160 | 126 | 160 |
| `run_speed` | 320 | 300 | 250 | 320 |
| `crouch_speed` | 104 | 160 | 125 | 160 |
| `jump_speed` | 400 (`GRAVITY * 0.5`) | 325 | 225 | 270 |
| `crouch_jump` | 0 | 45 | 0 | 0 |
| `steps` | 18 | 33, then 16.5 | 18 | 18 |
| `body` / `crouched_body` | 56 / 56 (no crouch) | 96 / 49 | 56 / 40 | 56 / 56 |
| `half_width` / `round_body` | 15 / box | 22 / round | 12 / box | 15 / box |
| `eye` / `crouched_eye` | 48 / 48 (`movement::EYE_HEIGHT`) | 85 / 43 | 52 / 36 | 56 / 56 |
| `grabs_ledges` | yes | no | no | no |
| `one_sided` | no | yes | no | no |
| `hard_landing` | none | Quake 3's | Quake 3's (assumed) | Quake 3's |

Elite Force's figures (since issue #41) are read from its single-player program, and its walking speed
also from its client program; `docs/games/ef/README.md` gives the address of each. Its falling damage is
**assumed**.

EF2's speeds and jump come from the game's `game.cfg`, per `ARENAVM.md`, and since `2fc2c6c` its eye
height from the game DLL's `sv_defaultviewheight` default (`0x10539a14`). The body's size and the
step heights come from the DLL too ([the player's body](../features/player-body.md)). The falling
damage is **assumed**, not measured from the original: see
[falling damage](../features/falling-damage.md) and the known gaps in
[implementation status](../implementation-status.md).

### Where games differ outside the profile

A profile holds tunable numbers, and in `rules` the things only some games do
([what a game declares](../features/game-profiles.md#what-a-game-declares)); `src/arena/` takes
its differences from there and tests no `GameId` (since issue #5). Format differences live with
their readers:

| What differs | Where |
|---|---|
| Map format | `Layout` table in `src/bsp.rs` |
| Skeleton and animation versions 2 to 4 | `src/skeletal.rs` |
| MD3 and MDR models | `src/parts.rs` (since issue #8) |
| Texture formats | `src/texture.rs`, `src/dds.rs` |
| Material dialect (`if`/`endif`, late lightmap stage) | `src/materials.rs`, `load_layers` in `src/render/surfaces.rs` |
| Game loop | Alice: Looking Glass's; others: `src/arena/` |
| Level scripts | `src/arena/script/`; the first Elite Force: `src/games/ef1/` ([compiled level scripts](../features/compiled-level-scripts.md)) |

Drawing, sound and solids ask the profile's rules instead (`Rules::drawing`, `Rules::sounds`,
`Rules::collision`; see [rendering](rendering.md#what-a-game-declares-for-drawing), [audio](audio.md) and
[collision](collision-movement.md#what-a-game-declares-for-collision)). `collision.rs`
and `movement.rs` read body height and speeds from the profile. No shared file names a game; the
gate fails when one does ([testing](../testing.md#shared-code-names-no-game)).

`Rules::new_game` (since #58) is declared by the first Elite Force alone: the campaign's first map and how to read the skills'
names ([skill levels](../features/skill-levels.md#the-first-elite-force)).

Since issue #34 her level, model and weapon values are declared from `src/games/alice/` too: her
control list (`controls::BINDINGS`, `Rules::commands`), her emitter rules (`emitters.rs`), the
pickup burst (`pickup_burst.rs`), the sky rules of her maps (`skies.rs`), the croquet ball's lights
(`weapons.rs`), the clip that keeps a placed model still, and the classnames of her ropes and push
boosters. Shared code keeps the mechanisms and takes the values as data. Since issue #35 Elite Force
II's data file, screen, entity class and animation names are declared the same way
(`Rules::files`, `screens`, `classes`, `clips`, in `src/games/ef2/names.rs`), so another game on the
shared loop declares its own or none. `Assets::localise` adds the language folder's files under
their plain names once a game is activated. The gate fails on any name of one game's data
([testing](../testing.md#no-name-of-one-games-data)).

## Key Symbols

| Symbol | Role |
|---|---|
| `GameId` | `Alice`, `EliteForce`, `EliteForce2`, `Quake3Family` |
| `Profile` | The record above |
| `alice::PROFILE`, `ef1::PROFILE`, `ef2::PROFILE`, `Q3` | The four profiles (constants) |
| `Rules`, `Rules::NONE` | What a game declares beyond numbers; nothing |
| `ef2::RULES` | Elite Force II's rules |
| `ef1::RULES`, `ef1::is_data` | Elite Force's rules (keys, starts, level scripts, what stands in its maps); whether `IBSP` data is its |
| `Files`, `Screens`, `Classes`, `Clips` | The names a game declares; `ef2::names` holds Elite Force II's |
| `QUAKE3_LANDING` | `[(775., 10.), (633., 5.)]`: landing speed and damage, hardest first |
| `detect` | Profile from the map magic, and `ef1::is_data` for `IBSP` |
| `activate`, `active` | Set once; read anywhere |

## API Reference

```rust
pub enum GameId { Alice, EliteForce, EliteForce2, Quake3Family }
pub struct Profile {
    pub id: GameId, pub slug: &'static str, pub label: &'static str,
    pub walk_speed: f32, pub run_speed: f32, pub crouch_speed: f32,
    pub jump_speed: f32, pub crouch_jump: f32,
    pub steps: &'static [f32],
    pub body: f32, pub crouched_body: f32, pub half_width: f32, pub round_body: bool,
    pub eye: f32, pub crouched_eye: f32, pub grabs_ledges: bool, pub one_sided: bool,
    pub hard_landing: &'static [(f32, f32)],
    pub rules: &'static Rules,
}
pub fn detect(assets: &mut Assets) -> Result<Profile>;
pub fn activate(profile: Profile);
pub fn active() -> Profile;
```

`label` is a generic name shown to the player ("EF2 data"), never a trademark.

## Debugging

| Symptom | Check |
|---|---|
| Wrong game detected | The first `maps/*.bsp` in name order decides. A stray map from another game in the data changes it. |
| Player height or speeds look wrong | The developer overlay shows feet, velocity, crouch; `--arena-path-check` measures a run or jump with the real physics. |
| An Alice regression after a profile change | `--validate-all`; Alice never calls `activate`, so any `active()` read on its path returns `ALICE`. |
