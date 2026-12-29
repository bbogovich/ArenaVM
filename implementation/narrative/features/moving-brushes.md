# Brushes that move by themselves

## What

In Elite Force's maps some brushes and timers go without a script: stasis doors fade, platforms rise, trains run round their
corners, and other brushes bob, turn or swing. Since #93 they do what the maps' keys ask, in the maps for several players too.
Before, they stood where they were placed, solid and drawn. Doors that slide are in
[compiled level scripts](compiled-level-scripts.md#doors-sounds-triggers-and-usable-brushes).

Items: R-EF-004; SCR-EF-01; A-EF-001.

## What the keys do

Read from the maps and from the game's library without running it. The value when a key is unset is in brackets.

| Class | What it does |
|---|---|
| `func_stasis_door` | Fades away over 1 s, solid until it is gone; open, it looks every 2 s and stays while someone is within 128 units of its middle; then it is solid at once and fades back over 1 s. The same sound both ways. One without a `targetname` and without flag 128 opens for whoever comes within 96 units of its faces; the others wait to be used. A `target` goes off as it opens. `wait` and `angle` aren't read |
| `func_stasis_door` `target2` | Names another that stands in the same place: that one is away while this one is there. Once this one has opened, it is gone for good and the other has the opening |
| `func_plat` | `speed` (200), `dmg` (2), `lip` (8), `height` (its model's, less `lip`). It starts down. Stepping on it or a use sends it up; it comes down 1 s after it got there or was last stood on. Flag 8: a use sends it the other way, and it stays. It harms who is in its way and turns back, or with flag 4 presses on |
| `func_train` | `speed` (100), `dmg` (2). It starts at the first `path_corner` its `target` names and sets off by itself. Each corner gives the speed to the next (`speed`), a stop there (`wait`) and what goes off as it gets there; at one with no next it stops. Its model's lowest corner isn't on the path: its origin is |
| `func_timer` | Fires its targets each `wait` (1) seconds, up to `random` (1) more or less. Flag 1 starts it going; a use turns it on, firing at once, or off |
| `func_bobbing` | `height` (32) either way in `speed` (4) seconds a cycle, from `phase`; along x with flag 1, y with flag 2, else up and down. Flag 4 starts it still; a use stops and starts it. `dmg` (2) |
| `func_rotating` | `speed` (100) degrees a second, about z; flag 4 about x, flag 8 about y |
| `func_pendulum` | `speed` (30) degrees either way, as often as a pendulum as long as the brush hangs down, from `phase` |

`noise` on any of them is looped while it goes.

## How

1. They are plain entities of the script `World`, so they are solid, drawn, found by scripts and carry riders
   ([lifts](lifts.md)) as anything a script moves does. There is no second mover.
2. `going::setup` reads the keys as a level starts. `Scene::go_on` runs in each tick, after what went off, and moves each
   with `World::send`.
3. `Scene::set_off` hands a use, from a target or a script, to `use_going`.
4. When a script moves or turns one, `taken_over` ends what it did by itself, so nothing moves twice. A stasis door stays one.
5. A stasis door fades by the entity's alpha. Sight and sound pass it through `Areas::set_way`, as they pass a door.
6. What a brush that turns has on it is carried round (`Ent::turns_riders`).
7. All of it is in the saved game (`Kept::going`). A save from before #93 starts them anew.

## Where

| File | Symbols |
|---|---|
| `src/games/ef1/level/going.rs` | `CLASSES`, `Going`, `setup`, `Scene::go_on`, `use_going`, `taken_over` |
| `src/games/ef1/level.rs` | `Kept::going`; the calls in `run`, `set_off`, `put` |
| `src/arena/script/stage.rs` | `World::shape_at`, `box_at`: a brush's solid shape and model bounds at a place |
| `src/arena/script/noise.rs` | `Areas::set_way` |
| `src/arena/script/usables.rs` | `sounds_from`: a sound comes from where the brush is. It came from twice the origin for brushes with an origin brush |

## Assumed

- A train waits, without harm, for one in its way. No train of the campaign meets anybody on its path by design.
- A bobbing brush harms by its `dmg` whom it goes into, and goes on. Turning and swinging ones harm nobody.
- `dn4`'s one platform is named `startplat`, and no entity or script names it. It stays down, out of sight below the floor, as its keys say, and the player starts 8 units lower than before.

## How to test

| Test | Expect |
|---|---|
| Unit tests in `src/games/ef1/going_tests.rs` | Pass |
| `--map stasis1`, a drive that puts the player at 480 -790 and walks to 760 -790 | The stasis door at 672 fades, lets the player through and comes back |
| `--map borg2`, a drive that puts the player at 1168 -534 276 | The train carries the player along its corners |
| `--map shipwrecked`, a drive that puts the player at 36 256 128 | The platform goes up with the player |
| `ARENAVM_TRACE_SCRIPTS=1` with any of these | Lines `going …` for what sets off and stops |

## Revision history

| Date | Change |
|---|---|
| 2026-12-29 | Page added (#93) |
