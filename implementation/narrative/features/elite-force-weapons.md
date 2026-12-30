# Elite Force's weapons, items and display

## What

The first Elite Force's player holds, fires and changes the game's weapons, picks up what the maps
place, restocks at consoles, and sees health, armour and ammunition on the game's own display. Which
figures are the game's and which are assumed is in the engine's `docs/games/ef/README.md`.

Items: R-EF-007 (issues #43, #54); SCR-EF-01.

## How

Elite Force II's weapons are described by model definitions the shared arsenal reads. This game's are
in two tables and its program, so it does that work itself. `Rules::arms` names an `Arms`
(`src/arena/script/arms.rs`): functions that the shared loop calls where it would do the work. A game
that declares none keeps the shared behaviour, untouched.

| `Arms` | Called | Elite Force's |
|---|---|---|
| `weapon` | A weapon by its path, for one carried into a level or a save | `weapons::weapon` |
| `start` | A level is loaded and the player stands in it | `weapons::start`: what they are given; items put down on the floor |
| `fire` | The trigger is held on one way of firing | `weapons::fire`: cost, rate, sounds, then the shared `arsenal::shoot` |
| `tick` | Each frame that isn't paused | `weapons::tick`: pick-ups and stations (`items::tick`), the weapon coming out, power coming back |
| `command` | One of its own commands was pressed | `weapons::command`: weapon by number, next, previous |
| `fired` | An entity is set off | `items::fired`: `target_give` and items that wait. What goes off reaches it through the [level scripts](compiled-level-scripts.md) |
| `hand`, `hold` | The weapon held changed; each frame | `hand::assemble`, `hand::hold` |
| `display` | The display is drawn | `display::pictures`, on a page 640 by 480 |

What they build on is shared: the weapons and pools of `Arsenal`, `shoot`, `launch`, `World::blast`
and harm through `World::hurt_at`. Two more are shared and any game can use them: `homing::steer`, for a
round that has a `Round::homing`, and `Picture`s of negative size, which the page draws mirrored.

1. **Tables.** `weapons::read_tables` reads `ext_data/weapons.dat` and `items.dat`. `build` turns a
   weapon into a shared `PlayerWeapon` and its missiles into `Round`s, kept in `World::rounds` under
   `ext_data/weapons.dat#<name>/<way>`. `ways` holds what the tables don't: damage, speed, blast.
2. **Items** are entities whose class the table names. They are marked `Ent::loose`, so that one with
   no name is drawn by a transform of its own and goes when it is taken.
3. **Stations** are known by their class (`items::station_of`). What one has left is in its entity's
   variables, so saves keep it.
4. **The hand.** `viewer/hand.rs` draws an assembly of rigid parts at the eye
   ([models](../architecture/models.md)). The game's `_hand` model has no surfaces; its tags carry the
   weapon, the barrels and the movements.

## Harm to characters

Every shot ends in `World::hurt_at(target, damage, means)`, with the weapon's name as the means, so
a character that can be hurt is hurt by these weapons with nothing added here.

## Zoom, seeking and used-up consoles

5. **Scope.** `zoom::tick` closes `Arsenal::sight`, the field of view the camera takes, while `+zoom`
   is held, and `zoom::pictures` lays the scope under the display's figures. The scan lines and the
   scrolling of its bars are not reproduced.
6. **Seeking.** The photon burst's second round carries a `Homing`: the game's times and distances.
   `arena/script/homing.rs` looks ahead and to each side with the trace shots use, and turns the round.
7. **Used-up consoles.** `fixtures::used_up` names each class's empty model as its `Used` version, and
   `items::drained` sets it when nothing is left. A crystal station is
   solid, so its touch box is a unit wider than the model.
8. **Level scripts.** `script_arms::set` answers `SET_ARMOR` and `SET_WEAPON`. Health and armour
   set for the player stop at the most they may have (`skill::max_health`; `efgamex86.dll` `Q3_SetHealth`,
   read, not run): voy6's doctor gives 999 and the player leaves with 100. A character told to
   `drop` throws the weapon down (`level/dropping.rs`): an item like the map's own, kept in saves, whose
   taking sets off the character's `opentarget`. It stops where it lands (assumed: no bounce).

## Checked by

Unit tests in `src/games/ef1/arms_tests.rs`, `hand.rs`, `controls.rs`, `zoom/tests.rs`,
`script_arms/tests.rs` and `src/arena/script/homing.rs`; the census
`the_real_tables_name_what_the_data_has`, which needs the game's data (`ARENAVM_EF_DATA`); the
drives `firing-range.drive` and `armoury.drive` in `scripts/drives/ef/`.
