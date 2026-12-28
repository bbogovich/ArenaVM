# Secrets and the Secrets menu

## What

Golden starships hidden in the levels can be collected. Each counts once towards the setting
`g_secretCount`, and the game's own Secrets screen reads that setting: the main menu shows its
Secrets button from the first ship, and each of the six secret maps opens at its own count. The
count lasts across every game played, and the ships taken in the current game travel with the
player between levels and into saves. Separately, the secret areas a level marks with
`trigger_secret` are counted per level for the objectives and level-exit screens. All of this
is since `1bedc2a`; before, no ship could be collected and the Secrets screen never opened.

## How

1. **Collecting.** A model definition with `classname SecretItem` is a pickup under any map
   classname (`Pickup::Secret`, see [pickups](pickups.md)). Walking within 52 units takes it,
   always, with its pickup sound. `tick_pickups` records it in `World::secrets` as
   `"<map> <x> <y> <z>"` (the level's name, `World::map_name`, and its origin rounded), so the
   same ship is the same entry however often it is taken.
2. **Carrying and saving.** `World::secrets` goes with the player to the next level in `Carry`,
   and into saves as `Save::secrets`.
3. **Counting.** Each frame the game loop calls `Settings::add_secrets(&world.secrets)`. Any entry
   not yet known is added to the setting `arenavm_secretstaken` (the entries joined by `;`), and
   `g_secretcount` becomes the number of known entries, or stays at its value if that is higher.
   Both are written to `<home>/<game>/settings.cfg` at once, so the count spans every game.
4. **The menus.** Widgets in `.urc` files may carry three keys the interface reads since
   `1bedc2a`:

    | Key | Meaning |
    |---|---|
    | `cvarvisibility <cvar> <value> [op]` | `Widget::shown_if`: the widget is drawn and chosen only while the test holds |
    | `cvarcheckdisable <cvar> <value> [op]` | `Widget::disabled_if`: while the test holds, the widget is greyed out and can't be chosen by mouse or controller |
    | `disabledfgcolor r g b a` | `Widget::disabled_fg`: the greyed text colour (without it, the text at 35% opacity) |

    A test (`Condition`) compares the setting with the value by the operator (`<`, `<=`, `>`,
    `>=`, `!=`, else equal), as numbers when both are numbers (an unset setting counts as 0),
    otherwise as text without case. A label linked to a setting (`linkcvar`) with no title of its
    own shows the setting's value, which is how the Secrets screen shows the count.
5. **What the data does with it.** The main menu's Secrets button shows from 1 ship; the Secrets
   screen greys each secret map out below 10, 20, 35, 45, 60 and 70 ships. In order its buttons
   load `secret1`, `secret2`, `ef2_minigame2`, `zoo1`, `secret3` and `testmorph` (`051c2d7`
   checked the last three; see [fixed-camera levels](fixed-camera-levels.md) for the third).
6. **Secret areas.** `trigger_secret` triggers fire once (`Ent::once`); each fire adds one to
   `World::secret_areas` (saved as `Save::secret_areas`, not carried to the next level). The HUD
   statistics `secretsfound` and `secretstotal` (`Stats::secrets_found`, `secrets_total`) are
   that count and the number of `trigger_secret` entities in the level.

```mermaid
flowchart LR
    SI["SecretItem pickup"] --> TP["tick_pickups"]
    TP --> WS["World::secrets<br/>'map x y z'"]
    WS --> CA["Carry (next level)"]
    WS --> SV["Save::secrets"]
    WS --> AS["Settings::add_secrets (each frame)"]
    AS --> ST["arenavm_secretstaken; g_secretcount"]
    ST --> CFG[("settings.cfg")]
    ST --> CO["Condition::holds:<br/>cvarvisibility, cvarcheckdisable"]
    CO --> UI["main menu Secrets button;<br/>Secrets screen buttons, count label"]
    TS["trigger_secret fires (once)"] --> SA["World::secret_areas"]
    SA --> HS["Stats: secretsfound / secretstotal"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `Pickup::Secret`, `pickup_of` (`secretitem`), `tick_pickups` |
| `src/arena/script/acting/bodies.rs` | `place_cast`: a secret item is a pickup whatever its map classname |
| `src/arena/script/world.rs` | `World::map_name`, `World::secrets`, `World::secret_areas`; `trigger_secret` once and counted in `World::fire` |
| `src/arena/script/mod.rs` | `start_level` sets `World::map_name` |
| `src/arena/script/savestate.rs` | `Save::secrets`, `Save::secret_areas` (`#[serde(default)]`, so older saves load) |
| `src/arena/ui.rs` | `Condition` (`read`, `holds`), `Widget::shown_if`, `disabled_if`, `disabled_fg`; `Settings::add_secrets`, `SECRETS_TAKEN`; the setting-linked label; `buttons` skips hidden and greyed widgets; `Stats::secrets_found`, `secrets_total` |
| `src/arena/viewer/level.rs`, `src/arena/viewer/hud.rs` | `Carry::secrets`; `ui.settings.add_secrets` and the secret stats each frame |

## Why

- **The game's own unlock rules.** The Secrets screen's conditions are in its `.urc` file as
  `cvarvisibility` and `cvarcheckdisable` tests on `g_secretCount`. Reading those keys, rather
  than writing the thresholds into ArenaVM, makes the data decide and makes the keys work on any
  other screen that uses them.
- **Counted once, by place.** A ship has no name of its own; its level and position identify it,
  so picking it up again after a reload or a replay doesn't count twice.
- **Across every game (assumed).** How the original counts, per game or for ever, is in its
  executable, not the data. ArenaVM keeps the list in `settings.cfg` and counts across games;
  that choice is **assumed**. `g_secretcount` is never lowered, so a value set by hand stays.
- **`secretsfound` means the areas (inferred).** The level-exit and objectives screens show found
  and total secrets; they are taken to mean `trigger_secret` areas rather than ships.

!!! note "Testing the secret maps without collecting"
    Put `g_secretcount<TAB>70` in `<home>/ef2/settings.cfg` (as `ARENAVM.md` says) to open every
    secret map on the Secrets screen.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_secret_item_is_counted_once_by_where_it_was` (`src/arena/script/arsenal.rs`) | Removed and recorded once as `m1 10 0 0` |
| Unit test `widgets_test_settings_and_count_secrets_once` (`src/arena/ui.rs`) | `cvarvisibility` hides with no secrets; two ships counted once each however often added; `cvarcheckdisable g_secretCount 10 <` greys until 10; a plain test compares equal |
| In `m1l1a-borg_sphere`, stand on a golden ship (`ARENAVM_TELEPORT`) with `ARENAVM_TRACE_SOUND=1` | Its pickup sound; `settings.cfg` then has `g_secretcount 1` (how `1bedc2a` was checked) |
| `g_secretcount 35` in `settings.cfg`, then `ARENAVM_MENU=secrets arenavm --data <discs> --frames N --capture out.png` | The count shows 35; maps 1 to 3 lit, 4 to 6 greyed |
| Hand test: the main menu with `g_secretcount` 0, then 1 | No Secrets button, then one |

Known gaps: the 14 concept-art `Secret` objects in `global/gameplay.gdb` are shown nowhere, and
`zoo1`'s gallery needs the tricorder scan to show its captions (not implemented). Per-game
detail: `docs/games/ef2/ITEMS.md` and `MENUS.md` on the `arenavm` branch. `1bedc2a` ("Collect
golden starships and unlock the Secrets screen from its own conditions"), after 0.8.7; in 0.8.8.
