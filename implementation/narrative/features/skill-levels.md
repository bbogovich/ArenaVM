# Skill levels

Items: R-EF2-003 (C2), R-EF-001 (C4), R-EF-004 (C10).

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

## The first Elite Force

Since #58 the first Elite Force asks for the skill and plays the maps on it.

**What.** New Game on its [main menu](menus-settings.md) leads to a page of four skills and starts `borg1` (SCR-EF-04). Its
list of maps, reached from the menu's MAP LIST, still has "New Game" first, and every row picked there leads to
"Choose the skill" (SCR-EF-02). Four choices, with the names and notes of
`ext_data/sp_buttontext.dat`: since #78 "EASY, FOR CADETS" first, the first skill with the health
and armour limit at 200, then the three skills. An entity whose spawn flags leave it out on the skill is absent,
scripts asking for `SET_SKILL` are told it (0, 1 or 2), a level change keeps it, and a save holds it.
Elite Force II's skill is as above, untouched.

**How.** `Rules::new_game` (none for other games) names the first map and reads the skills.
`viewer/newgame.rs` adds the row and the screen and puts the choice in the setting `skill`, which in
such a game always holds the running game's skill: a level change loads the next map for it
(`Difficulty::for_skill`), and loading a save sets it from the save first (`keep_skill`; a save
without one is medium). The loaded map's `difficulty` is what the world, the placed models
(`Scene::load_for`) and the game's `skill::of` read. An entity left out is marked removed as it is
added. The limit is the setting `handicap` (default 100), set with `skill` by the choice, put in
`World::handicap` as a level loads and kept in a save (`Save::handicap`; none means 100).
`skill::max_health` is the one place the game's rules ask it: no more than 100 above the first skill.
A level loaded with nothing brought starts at the limit (`weapons::start`), a level change carries the
health as it was, stations fill health and armour to the limit and the display's bars are full at it
(the display's part **assumed**). Developer jumps from the backquote list and `--map` ask nothing; `--map` plays on the
setting.

**Where.**

| File | Symbols |
|---|---|
| `src/games/ef1/skill.rs` | `NEW_GAME`, `of`, `max_health` (the one place to ask the skill and the limit), `census` |
| `src/games/mod.rs` | `Rules::new_game`, `NewGame`, `Skill` |
| `src/arena/viewer/newgame.rs` | `choose_start`, `ask_skill`, `keep_skill`, `SKILL` |
| `src/bsp.rs` | `Difficulty::for_skill`, `Difficulty::skill` |
| `src/arena/script/world.rs` | entities left out marked `removed` |
| `src/arena/script/savestate.rs` | `Save::skill` |
| `src/games/ef1/level.rs` | `SET_SKILL` |

**Why.** The bits are those the maps and the game's library use: an entity stays unless its spawn
flags have the bit 8 + skill. The names are paired with skills 0, 1, 2 by their order in the data
(**assumed**). The program's screen sets `g_spskill` and `handicap` to 0 and 200 for the cadet's
choice, then 0, 1 and 2 with 100 (`efuix86.dll`), and the game limits health by them
(`efgamex86.dll` `ClientUserinfoChanged`); both read, not run. The original also starts a player with
armour equal to the limit, which ArenaVM doesn't do on any skill. Damage and aim don't change with the skill here (#44).

**How to test.**

| Test | Expect |
|---|---|
| `cargo test --release a_skill_leaves_its_own_out_and_is_told_and_kept` | Passes (`src/games/ef1/level.rs`) |
| `cargo test --release cadet` | Passes: the four choices, the limit, a station filling to 200 |
| `ARENAVM_SKILL=0 ARENAVM_HANDICAP=200` with `--map borg1` and `--frames` | The end line has health 200 |
| `cargo test --release new_game_is_listed_above_the_maps_and_starts_the_first an_old_save_is_a_medium_one` (one at a time) | Pass (`viewer/newgame.rs`) |
| `--arena-level-script-check` on the game's data | `600 of 63576 entities of 104 maps are left out on easy, 357 on medium, 164 on hard` |
| `ARENAVM_CHOOSE=new` with `--frames` and `--capture` | The four choices for `borg1`, no level loaded |
| `ARENAVM_SKILL=0` and `=2` on `_holodeck_proton`, `--view-from "-1100 -2800 10 180 -8"` | A guard is absent on easy and there on hard |
