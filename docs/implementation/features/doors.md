# Doors

## What

Doors (`func_door`) slide as their map keys say: direction from `angle`, travel from the size
less `lip` (8 by default), `speed` (100 by default), sounds, and how long they stay open. They
open when a script or a panel fires them, when Use is pressed near them if they have neither
`spawnflags` 64 nor 128 (since `ecc82b8`; some 200 doors have a panel or script instead, and a
128 door only sounds locked), or, with bit 64, as someone comes near (**inferred**). A door blocked by the player stops. Since 0.9.3's commits:

- **Toggle doors** (`4fb4bb2`). A door with `spawnflags` bit 32 stays open until a script closes
  it, or since `4c6e449` until it is fired again (a door with bit 32 or 1 closes when fired while
  open, `0x101c2316`); others close after their `wait` (3 s without one), which starts over when
  they are opened again meanwhile (`f0e9d43`, `0x101c11b8`). Bit 32 is **inferred**: every door a
  level script both opens and closes carries it (`m3l1a`'s airlock and cargo bay doors, `m3l1b`'s
  turbolift, `m6l0`'s transporter room).
- **Brushes start as their map keys say** (`4fb4bb2`). A brush entity's `notsolid` and `hide` keys
  start it not solid or hidden, as the script commands of those names would. Across the maps 48
  brushes start hidden and 6 not solid.
- **Leaves open together** (`7eb72a5`). Firing a `func_door` opens every `func_door` with the same
  name, so a door of two leaves opens whole. A leaf with `spawnflags` bit 4 opens alone (**assumed**,
  after Quake's "don't link"). Since `e045c47` doors whose closed shapes touch also open and
  close together, unless either has that bit (the bit's meaning is **inferred**).
- **Scripts set them** (`1d6c61c`). `wait` sets how long a door stays open (-1: for good) and
  `noise` the sound it makes when used. Kept in saves. A door a script removes or makes notsolid
  stops blocking the way (`7820b11`).
- **Curved parts are solid** (`ecc82b8`), so a barred gate stops the player.
- **Doors with an origin brush open on approach** (`ad05f01`). A door whose model has an origin
  brush keeps its BSP bounds about that origin, so its "someone near" box sat at the world's
  centre and the door never opened (`m4l1a`'s `jimmyjuicer`, the door at x -880). Door bounds now
  come from the door's brushes.

Before, `m3l1a`'s airlock never let the team in: its doors (spawnflags 160) closed 3 s after the
script opened them, and the invisible airlock clip, which the map marks `notsolid` until the team
is inside, was solid from the start, so neither the team nor the player could pass the open door.
And `m3l2` starts in a turbolift whose two door leaves share a name; the script opens them with
`triggerentity` on the name, which opened only the first leaf, so the player could not leave the
car.

## How

1. **Wait.** `Movers::load` (`src/arena/movers.rs`) reads each door's `wait` through `door_wait`:
   -1 (stay open) when `spawnflags & DOOR_TOGGLE` (32) is set, else the map's `wait`, else 3 s. A
   map `wait` of -1 already meant staying open.
2. **Map keys on brushes.** `World::new` (`src/arena/script/world.rs`) makes an entity solid
   unless it is a `script_object` with spawnflag 1 or its `notsolid` key is set to anything but 0,
   and hidden when its `hide` key is set to anything but 0.
3. **Linked leaves.** When `World::fire` fires a `func_door`, it reads the door's `spawnflags`;
   unless bit 4 is set and the door has a name, every `func_door` sharing that name
   (`World::all_named`) gets an `Event::OpenDoor` for its model. The game loop's movers open each
   one.
4. **Use on an open doorway.** Use shuts every leaf of the open doorway faced, not only the leaf looked at: `Movers::faced_with`
   marks the other leaves linked to it that can be shut by hand (not locked, not opened on approach, not held elsewhere), as
   `gamex86.dll` `0x101c19a4` passes a use on any leaf to the team's master (issue #101). A leaf that opens alone, and a game that
   gives doors teams of their own (Elite Force), are unchanged. Test `use_shuts_every_leaf_of_an_open_doorway` (`movers.rs`).
5. **Bounds from the brushes.** Since `ad05f01` `Movers::load` builds the door's collider first
   and takes its bounds from `Collider::extent`, falling back to the model's BSP bounds only when
   the collider has none; the approach test (`near`) uses them.

## Where

| File | Symbols |
|---|---|
| `src/arena/movers.rs` | `Door`, `DOOR_AUTO_OPEN` (64), `DOOR_TOGGLE` (32, since `4fb4bb2`), `door_wait`, `Movers::load` (bounds from the collider since `ad05f01`), `near`, `travel`, `direction` |
| `src/arena/script/world.rs` | `World::new` (`notsolid` and `hide` keys); `World::fire` (linked leaves); `Event::OpenDoor` |
| `src/arena/viewer/step.rs` | `run`: doors wanted by Use, a script or approach; blocked doors stop |

## Why

- **The airlock must stay open.** The team follows the player into `m3l1a`'s airlock only once
  its doors stay open until the script closes them; with a 3 s close they shut before the team
  arrived. Every door a script both opens and closes has bit 32, so the bit is read as "wait for
  the script".
- **The map says what starts hidden or not solid.** The keys mean what the script commands of
  the same names do, so a brush starts as a script would have left it. `m3l1a`'s airlock clip is
  marked `notsolid` until the team is inside; started solid, it blocked the open doorway.
- **Two leaves, one name.** Scripts fire a door by its name and expect the whole door to open.
  Quake's doors link leaves that touch unless told not to; ArenaVM links by name, and takes bit
  4 as the don't-link flag by analogy, unconfirmed.
- **Where the door is, not where its origin is.** A brush model's BSP bounds are about its origin
  brush when it has one; its brushes say where it stands in the world.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_toggle_door_stays_open_and_others_keep_their_wait` (`movers.rs`) | Pass: flags 160 and 164 stay open; 64 waits 3 s; a map `wait` of -1 or 5 is kept |
| Unit test `map_keys_notsolid_and_hide_start_a_brush_that_way` (`world.rs`) | Pass |
| Unit test `firing_one_door_leaf_opens_the_others_of_its_name` (`world.rs`) | Pass: two leaves open together; a leaf with spawnflag 4 opens alone |
| `ARENAVM_DRIVE=@scripts/drives/ef2/m3l1a-forever.drive` from `m3l1a`'s arrival save | The airlock stays open, the clip doesn't block the doorway, the team comes in and `m3l1b-forever` loads (at `23839b1`) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m3l2-forever.drive` from `m3l2`'s arrival | Both turbolift leaves open and the player leaves the car (at `7eb72a5`) |
| `scripts/drives/ef2/m4l1a-attrexian_station.drive` (from the cart-puzzle save) | The `jimmyjuicer` door at x -880 opens as the player comes near, into the weapon dude's scene (at `ad05f01`) |
| `scripts/check.sh` | Passes (`4fb4bb2`, `7eb72a5`, `ad05f01`) |

Known gaps: bits 32, 64 and 4 are read from how the maps use them, not from the game's code; 63 of
751 doors don't test as blocking when closed (not checked whether by design). Saves made before
`4fb4bb2` keep the old door and clip state. Doors still close after their `wait`, so a scripted
route that reaches a door late or at an angle sticks on its frame. See
[game loop](../architecture/game-loop.md#doors) and [level scripts](../architecture/level-scripts.md).
