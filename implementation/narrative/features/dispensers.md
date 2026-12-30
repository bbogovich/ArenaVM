# Dispensers (health, armour and ammunition terminals)

## What

Wall terminals give health, armour or ammunition while the player uses them, at the rate their
definition sets, until the player is full or the terminal is empty. A terminal whose definition
says `dispenser_instant` keeps going after one press, and one with `dispenser_regenrate` refills
itself while no one is using it. Since `e26a6f3` energy terminals (`dispenser_type ammo`) fill
the ammunition pool they name; before, every terminal that wasn't an armour terminal healed, so
the game's 14 energy terminals gave health instead.

Since `7820b11` a spawner given a model stays a spawner, so mission 11's ammunition beams in.

## How

1. When a level's cast is placed (`acting::place_cast`), each entity's TIKI is read once by
   `dispenser_of`. Only definitions whose server-side `classname` is `Dispenser` count.
2. From the definition:

    | Key | Field | Default |
    |---|---|---|
    | `dispenser_type` | `kind`: `health`, `armor` or `ammo` | `health` |
    | `dispenser_subtype` | `subtype`: the ammunition pool an `ammo` terminal fills (since `e26a6f3`) | none |
    | `dispenser_maxamount` | `left` and `most`: what it holds, and holds again when refilled | 100 |
    | `dispenser_rate` | `rate` per second, at least 1 | 20 |
    | `dispenser_regenrate` | `regen`: refill per second while not running (since `e26a6f3`) | 0 |
    | `dispenser_instant` | `instant` | off |
    | `dispenser_soundname` | `sound` | none |

3. Each frame, `tick_dispensers` first refills an idle terminal by `regen × dt`, up to `most`.
   If Use is pressed within 96 units of the terminal (measured from 40 units above the feet),
   the terminal has something left and the player isn't full, it starts and plays its sound.
   Full is 100 for health and armour, and `MAX_AMMO` (400) for a pool.
4. While running it gives `rate × dt`, never more than is left or than fills the player. An
   ammunition terminal keeps the part of a round it has given in `owed` and adds whole rounds to
   the pool as they add up. It stops when empty, when the player is full, when the player moves
   away, or — unless instant — when Use is released.

```mermaid
flowchart TD
    T["tick_dispensers, each frame"] --> R{"running?"}
    R -->|no| G["refill: left += regen × dt, up to most"]
    G --> U{"Use pressed, within 96,<br/>left > 0, player not full?"}
    U -->|yes| S["running; play dispenser_soundname"]
    R -->|yes| GV
    S --> GV["give min(rate × dt, left, room)"]
    GV --> K{"kind"}
    K -->|health| H["player_health"]
    K -->|armor| A["Arsenal::armor"]
    K -->|ammo| AM["owed += give; whole rounds →<br/>Arsenal::ammo[subtype]"]
    H & A & AM --> ST{"empty, full, away,<br/>or (not instant) Use let go?"}
    ST -->|yes| OFF["stop"]
```

A game whose stations are its own says what one has for the player through `Arms::refill` (`Refill`: whether the player is
short of it, whether there is more, whether it runs, whether it gives by touch). Only [drives](drive-routes.md) ask: they step over to a station
when hurt or short, in the first Elite Force too (`src/games/ef1/items.rs`, #98).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `Dispenser` (`kind`, `subtype`, `left`, `most`, `rate`, `regen`, `instant`, `sound`, `running`, `owed`), `dispenser_of`, `tick_dispensers`, `MAX_AMMO` |
| `src/arena/script/acting/bodies.rs` | `place_cast` attaches `Ent::dispenser` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/report.rs` | Calls `tick_dispensers(world, using, holding, dt)` each frame; the `--frames` run's last line lists health, armour and the ammunition pools |
| `src/arena/script/mod.rs` | `ARENAVM_TRACE=volumes` lists dispensers |

## Why

- **From the definition, not per level.** Terminals are TIKI `Dispenser` classes; reading their
  keys makes every terminal in the game work with no per-map code.
- **Part rounds kept.** A rate of 20 a second gives a fraction of a round each frame; rounding
  each frame's share would give nothing at high frame rates. Keeping the remainder in `owed`
  makes the rate the same at any frame rate.
- **`dispenser_instant` is inferred.** Taken to mean one press runs the terminal until the player
  is full or it's empty, from how the training level describes it. Not confirmed.
- **Full is 100, or the pool's 400.** Health and armour cap at 100 here, and a pool at the
  provisional `MAX_AMMO`; the game's own maximums are not read.

## How to test

| Test | Expect |
|---|---|
| Unit test `terminal_heals_until_full` (`src/arena/script/arsenal.rs`) | Health rises to 100 and the terminal stops |
| Unit test `energy_terminal_gives_its_ammunition` | The pool fills to `MAX_AMMO`, health is unchanged, the terminal stops |
| `ARENAVM_TRACE=volumes arenavm --data <discs> --arena-path-check "<map> 0 0 0 1 0 walk"` | Lists each dispenser with its settings |
| `ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 arenavm --data <discs> --map ent-deck8 --frames N`, at an energy console | The terminal's sound; the last line shows the pool risen and health unchanged (how `e26a6f3` was checked: 134 Plasma) |
| Hand test: hurt, then hold Use at a health terminal | Health rises; sound plays; stops when full |

Health and armour terminals date from 0.8.4; ammunition and refilling from `e26a6f3` ("Energy
terminals give their ammunition"), after 0.8.7; in 0.8.8. Item pickups are on
[pickups](pickups.md).
