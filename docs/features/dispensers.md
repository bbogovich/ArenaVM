# Dispensers (health and armour terminals)

## What

Wall terminals give health or armour while the player uses them, at the rate their definition
sets, until the player is full or the terminal is empty. A terminal whose definition says
`dispenser_instant` keeps going after one press.

## How

1. When a level's cast is placed (`acting::place_cast`), each entity's TIKI is read once by
   `dispenser_of`. Only definitions whose server-side `classname` is `Dispenser` count.
2. From the definition: `dispenser_type` (default health), `dispenser_maxamount` (default 100),
   `dispenser_rate` per second (default 20, at least 1), `dispenser_instant`,
   `dispenser_soundname`.
3. Each frame, `tick_dispensers`: if Use is pressed within 96 units of the terminal (measured from
   40 units above the feet), the terminal has something left and the player isn't full (100), it
   starts and plays its sound.
4. While running it gives `rate × dt`, never more than is left or than fills the player. It stops
   when empty, when the player is full, when the player moves away, or — unless instant — when
   Use is released.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `Dispenser`, `dispenser_of`, `tick_dispensers` |
| `src/arena/script/acting.rs` | `place_cast` attaches `Ent::dispenser` |
| `src/arena/viewer.rs` | Calls `tick_dispensers(world, using, holding, dt)` each frame |
| `src/arena/script/mod.rs` | `ARENAVM_TRACE=volumes` lists dispensers |

## Why

- **From the definition, not per level.** Terminals are TIKI `Dispenser` classes; reading their
  keys makes every terminal in the game work with no per-map code.
- **`dispenser_instant` is inferred.** Taken to mean one press runs the terminal until the player
  is full or it's empty, from how the training level describes it. Not confirmed.
- **Full is 100.** Both health and armour cap at 100 here; the game's own maximums are not read.

## How to test

| Test | Expect |
|---|---|
| Unit test `terminal_heals_until_full` (`src/arena/script/arsenal.rs`) | Health rises to 100 and the terminal stops |
| `ARENAVM_TRACE=volumes arenavm --data <discs> --arena-path-check "<map> 0 0 0 1 0 walk"` | Lists each dispenser with its settings |
| Hand test: hurt, then hold Use at a terminal | Health rises; sound plays; stops when full |
