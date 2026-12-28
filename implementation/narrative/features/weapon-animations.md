# Weapon animations

## What

Since `41bf7d0` the first-person hands play their weapon's own clips, as its definition lays them
out:

- a change of weapon puts the old one away with `putaway` before the next comes up with `raise`;
  the new weapon can fire at `raise`'s `ready` event (or when the clip ends);
- `reload_normal` plays when a clip is empty, and from the reload key;
- a mode with a charge time plays `charge`, then `charge_idle` while the trigger is held, and fires
  when it is let go;
- a clip that hands on to another with an `anim` event (the tricorder's `fire` → `fire_idle`) is
  followed;
- a `loopfire` mode (held-fire weapons such as the phaser, compression rifle and tricorder) keeps its firing
  clip going while the trigger is held, and pays for each shot the clip lets go; out of
  ammunition, the phaser drops to its weak `fire_noammo` beam (`MODE3`) and other weapons reload;
- `exit` events go off when a clip is left, however it was left, and `last` events once per cycle
  of a looping clip.

Before, the hands played only `raise`, one firing clip per shot and `reload_normal` when empty:
weapons changed at once, held-fire weapons restarted their clip on every shot, the tricorder never
moved (it has no firing mode), and `exit` events went off only when a clip reached its end.

Since `25bc975` scripts can put weapons away, lock the choice and hand one over
(`putawayweapon`, `deactivateweapon`, `disableuseweapon`, `giveweapon`); put away and locked are
saved.

## How

1. **Reading the weapon.** `read_weapon` now reads `MODE3` as well as `MODE1` and `MODE2`
   (`PlayerWeapon::modes` has three), and two more `modeset` keys: `loopfire` (`Mode::loopfire`)
   and `maxchargetime` (`Mode::max_charge`).
2. **Changing weapons.** `tick_view` compares the hands shown with the weapon in use. When they
   differ and hands are shown, it sets `Arsenal::lowering`, ends any firing or charging, plays
   `putaway` and waits for it (`ready_at`). Then it removes the old hands, makes the new ones and
   plays `raise`; `ready_at` is the end of `raise` (0.5 s if it has none), brought forward by its
   `ready` event. Changing back before the old weapon is away raises it again.
3. **Pulling the trigger.** `pull_trigger` marks the trigger held (`Arsenal::held`) and does
   nothing more while a mode is firing or charging, before `ready_at`, while lowering, or before
   this weapon's hands are up. With nothing to pay, it reloads (`reload_view`); if it can't, a
   `loopfire` mode with a no-ammunition clip fires that clip in `MODE3`, and anything else plays
   it once and waits 0.4 s. A mode with a charge time and a `charge` clip starts charging
   (`Arsenal::charging`). A `loopfire` mode plays its firing clip looping (unless the clip hands
   on to another as it ends) and sets `Arsenal::firing`. Any other mode plays its clip once,
   pays, and waits for it.
4. **Letting a shot go.** The clip's `shoot` events call `arsenal::shoot`, with the mode a
   `shoot MODEn` names. A `loopfire` mode pays for each shot there. One that can't pay sets
   `Arsenal::dry`, because the hands' clip can't be changed from inside one of its own events.
5. **Each frame.** `tick_view` acts on `dry` (the phaser's no-ammunition clip in `MODE3`, else
   reload, else idle). When the trigger is no longer held, a firing clip gives way to `idle` and a
   charge is fired (`release_charge`). A finished clip rests in `charge_idle` while charging,
   otherwise `idle`. A weapon's regeneration waits while it fires.
6. **Clip events.** `rig::sections` now tells `entry` (`When::Entry`, once as the clip starts) from
   `first`/`start` (`When::First`, each cycle) and `exit` (`When::Exit`) from `last`/`end`.
   `Actor::play` keeps a replaced clip's `exit` events in `Actor::pending`, and `Actor::advance`
   hands them back first. `acting::clip_events::apply_event` runs `anim` (play the next clip), and, for the
   hands only, `ready` and `changemode` ([tricorder view modes](tricorder-view-modes.md)).

```mermaid
stateDiagram-v2
    [*] --> Raising: weapon selected
    Raising --> Idle: ready event, or raise ends
    Idle --> Firing: trigger held, loopfire mode
    Idle --> Single: trigger pulled, other mode
    Idle --> Charging: trigger held, charge mode
    Firing --> Firing: clip comes round, shoot pays
    Firing --> NoAmmo: dry, weapon has fire_noammo (MODE3)
    Firing --> Reloading: dry, no such clip
    Firing --> Idle: trigger let go
    NoAmmo --> Idle: trigger let go
    Single --> Idle: clip ends
    Charging --> Single: trigger let go (release_charge)
    Idle --> Reloading: reload key, or empty
    Reloading --> Idle: reload_normal ends
    Idle --> Lowering: another weapon selected
    Lowering --> Raising: putaway ends
    Lowering --> Raising: changed back
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `Mode::loopfire`, `Mode::max_charge`, `PlayerWeapon::modes` (three); `Arsenal::held`, `firing`, `charging`, `lowering`, `dry`; `tick_view`, `pull_trigger`, `release_charge`, `reload_view`, `shoot` (with the mode a clip names), `play_view`, `view_shoots`, `clip_hands_on` |
| `src/arena/actors/rig.rs` | `When::Entry`, `When::Exit`; `sections` |
| `src/arena/actors/mod.rs` | `Track::advance` (`Entry`; `Last` each cycle when looping), `Actor::pending` |
| `src/arena/script/acting/clip_events.rs` | `apply_event`: `shoot`, `ready`, `changemode`, `anim` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/checks.rs` | `run`: the reload key calls `reload_view`; `ARENAVM_GIVE` (a list), `ARENAVM_SWITCH`, `ARENAVM_GOD`, `ARENAVM_FIRE=2`, `ARENAVM_FIRE_AT` |

## Why

- **The clips decide the timing.** The definitions already say when a weapon is ready (`raise`'s
  `ready`) and when each shot leaves (`shoot`), so the hands wait for those rather than for fixed
  delays. Fixed times are kept only as fallbacks for clips that are missing.
- **Pay per shot for held weapons.** A `loopfire` clip lets several shots go per cycle, so paying
  at the trigger would charge once for many shots. Paying in `shoot` makes the ammunition match
  what was fired (78 rounds over 4 s of phaser in the check below).
- **A flag, not a clip change, when dry.** `shoot` runs from inside the hands' clip event, while
  the actor is borrowed; changing its clip there would be lost. `dry` lets `tick_view` change it
  on the next frame.
- **Exit events queued.** A clip replaced part way never reaches its end, so its `exit` events
  have to be collected at the moment it is replaced; the next `advance` delivers them, so they
  run through the same path as every other event.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_GOD=1 ARENAVM_GIVE=<phaser .tik>,<compression rifle .tik>,<tricorder .tik> ARENAVM_SWITCH=7 ARENAVM_FIRE=1 ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map ent-training_weap1 --frames N` | One `weapon <time> <hands> clip <clip> loaded <n> view mode … of …` line per clip the hands start: `raise`, then the firing clip held while ammunition falls, `putaway` at 7 s, the next weapon's `raise` |
| The same with the compression rifle and an empty clip | `fire1` looping, `reload_normal`, `fire1` again |
| The same with the tricorder | `raise`, `fire`, then `fire_idle` (an `anim` hand-on) |
| `ARENAVM_CAPTURE_EVERY=<frames> … --capture out.png` | The hands in each clip |
| `scripts/check.sh` | Passes |

`41bf7d0` was checked this way: phaser raised then fired for 4 s spending 78 rounds; compression
rifle `fire1` → `reload_normal` on an empty clip → `fire1` → `putaway` at the switch → tricorder
`raise` → `fire` → `fire_idle`. The clip-event tests in `src/arena/actors/mod.rs` were updated for
`ClipEvent::block`; there is no unit test of the hands.

Known gaps (`ARENAVM.md`, `KNOWN_ISSUES.md`): (since `544a3a9` a charge changes the shot, [projectiles](projectiles.md);)
no spread patterns or knockback; the rare idle clips (`changeidle`) aren't played. Since
`cda5733` the hands' `setzoomstage` and `endzoom` events step and end the sniper rifle's zoom
([aim and zoom](aim-zoom.md)), and holstering plays `putaway` and later `raise`
([lean, holster and pause](lean-holster-pause.md)). The
skill level scales harm to the player since `33c204b` ([skill levels](skill-levels.md)).
