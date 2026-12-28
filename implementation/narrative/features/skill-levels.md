# Skill levels

Items: R-EF2-003 (C2).

## What

Since `33c204b` the skill level chosen on the New Game screen changes the game. The screen sets
the setting `skill` (0 Easy, 1 Normal, 2 Hard, 3 Very Hard), which nothing read before. The
gameplay database's `SkillLevel-PlayerDamage` object now scales the harm the player takes, from
Easy 0.5 to Very Hard 6 (Normal 1). Falls aren't scaled (**assumed**: the data doesn't say). Scripts
that read the setting (`getcvarfloat "skill"`, in two later levels) now get it; nothing else in
the data names a skill effect.

Since `172a12e` `m7l1b`'s generator can be worked on Easy, where its script puts up no puzzle.

## How

1. **The setting.** `skill` is one of the menus' settings (`Settings`), with a default of `1`
   in `SETTING_DEFAULTS`, so a game started without choosing is Normal.
2. **Each frame.** The game loop calls `World::set_skill(ui.settings.number("skill"))`.
   `set_skill` keeps the number in `World::skill`, rounds it to 0–3 to pick `easy`, `normal`,
   `hard` or `veryhard`, and looks that up in the gameplay database's `SkillLevel-PlayerDamage`
   object (`Gameplay::object`, `Object::number`) into `World::player_damage_scale`; none when
   the database lacks it.
3. **Harm.** `World::hurt_at` multiplies harm to the player by the scale (1 when none) before
   armour takes its share (`Arsenal::absorb`). Harm whose means is `falling` is neither scaled nor
   softened by armour. `World::damage_taken` records the harm before scaling.
4. **Scripts.** `getcvarfloat`, `getcvarint` and `getcvar` answer `skill` with `World::skill` (as
   a number, or as text for `getcvar`); any other setting answers 0 or empty text.
5. **Checks.** `start_level` sets `World::skill` to 1, so the headless checks run at Normal.

```mermaid
flowchart LR
    NG["New Game screen"] --> S["setting skill (0–3)<br/>settings.cfg"]
    D["SETTING_DEFAULTS skill 1"] --> S
    S -->|each frame| SS["World::set_skill"]
    G["gameplay database:<br/>SkillLevel-PlayerDamage"] --> SS
    SS --> K["World::skill"]
    SS --> PS["World::player_damage_scale"]
    PS --> H["World::hurt_at: harm × scale,<br/>then armour (not falls)"]
    K --> GC["getcvarfloat / getcvarint / getcvar skill"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::skill`, `World::player_damage_scale`, `World::set_skill`; `getcvarfloat`, `getcvarint`, `getcvar` in `commands/values.rs` |
| `src/arena/script/acting/harm.rs` | `World::hurt_at` |
| `src/arena/script/mod.rs` | `start_level` (Normal for checks) |
| `src/arena/ui.rs` | `SETTING_DEFAULTS` (`skill 1`), `Settings::number` |
| `src/arena/gameplay.rs` | `Gameplay::object`, `Object::number`; `Gameplay::add` (public for the test) |
| `src/arena/viewer/step.rs` | `run`: `set_skill` each frame |

## Why

- **From the data.** The New Game screen already set `skill`, and the gameplay database already
  holds the player-damage scales; applying them needs no figures of ArenaVM's own.
- **Falls not scaled.** Whether the original scales falling damage is in its executable; the
  database's object names player damage only. Leaving falls alone is **assumed** and listed under
  [deviations](../deviations/index.md#assumed-values-not-deviations-but-not-measured).
- **Read each frame.** The setting can change from the menus during play; reading it each frame
  costs one lookup and needs no change notice.
- **Only `skill` for scripts.** The scripts read no other setting that ArenaVM knows of; other
  names answer 0 rather than failing.

## How to test

| Test | Expect |
|---|---|
| `cargo test --release the_skill_level_scales_harm_to_the_player_but_not_falls` | Passes (`src/arena/script/acting/harm.rs`): Easy halves a hit, Hard triples it, a fall is unchanged |
| Put `skill<TAB>3` in `<home>/ef2/settings.cfg`, then play a level with enemies | Each hit takes far more health than at Normal |
| Choose Easy on the New Game screen, then check `settings.cfg` | `skill` is `0` |
| `scripts/check.sh` | Passes (the checks run at Normal) |

`33c204b` was checked with the unit test and the gate. Related: [gameplay
database](gameplay-database.md), [falling damage](falling-damage.md), [menus and
settings](menus-settings.md).
