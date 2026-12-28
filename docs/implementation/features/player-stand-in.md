# The player's stand-in

## What

Since `2fc2c6c` a level script's `fakeplayer` makes a character named `fakeplayer` that stands
where the player stands and faces the way the player faces, for a scene to move and speak through;
`removefakeplayer` takes it away. The game DLL documents the event as making a fake version of
the player (`gamex86.dll` events `0x104c3ae0` and `0x104c3b40`, read statically, never run;
`DLL_TASKS.md` T-31). Before, both commands were deferred (`LATER`), so `$fakeplayer` didn't exist:
its lines weren't spoken and cameras that watch it stayed put.

| Piece | What happens |
|---|---|
| `fakeplayer` | Any earlier stand-in is removed. A character is made at the player's feet, turned to the player's aim, solid, wearing the player's model, or `models/char/munro.tik` when the player has none (**assumed**; the scripts set the stand-in's model straight after). Its AI is off |
| `removefakeplayer` | The player takes its place (since `2833d03`), and every entity named `fakeplayer` is removed and made not solid |
| `model <path>` on a character | It wears the new body where it stands, keeping its name and whether its AI is on (the scripts give the stand-in its model this way) |
| The real player | Not hidden: ArenaVM doesn't draw the player's body in first person. Since `7820b11` nobody can hurt the player while a stand-in plays their part (`0x10299db4`) |
| Where the player ends up | Since `2833d03` `removefakeplayer` puts the player where the stand-in stands, facing as it does (`0x1029a1c4`); before, `m11l3b`'s opening left the player on a bridge that falls into the lava |

The stand-in takes the usual character commands (`warpto`, `anim`, `walkto`, `turntoangle`,
`playdialog` and the rest) and rides lifts like any character. Cutscenes in seven levels use it
(`m1l1a`, `m1l1b`, `m1l3`, `m3l1b`, `m8l2a`, `m10l1`, `m10l2a`, from the DLL task's count). Checked
in `m1l1a`'s lift scene: the stand-in rides the lift and the scene's camera, which watches
`$fakeplayer`, follows the riders down.

## How

1. **Making it.** The script command reaches `commands/player.rs`,
   which calls `acting::make_player_stand_in`: it removes any stand-in, picks the model
   (`World::player_model`, else the game's `Rules::stand_in_model`; with neither, no stand-in), loads its rig, adds an `actor` entity
   named `fakeplayer` at the player's origin with the player's yaw (`arsenal.forward`), gives it
   a body (`give_body`) and turns its AI off.
2. **Removing it.** `acting::spawning::remove_player_stand_in` marks every `fakeplayer` removed and not
   solid, and asks for collision to be rebuilt.
3. **A new body.** `model` given to a character other than the player (`commands/characters.rs`) calls
   `acting::change_body`, which loads the rig, keeps the model as the entity's `model` key and gives
   it the body again, with its AI flag as it was.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting/spawning.rs`, `acting/bodies.rs` | `make_player_stand_in`, `remove_player_stand_in`, `change_body` |
| `src/games/ef2/mod.rs` | `PLAYER_STAND_IN_MODEL` (assumed) |
| `src/arena/script/world.rs` | `fakeplayer`, `removefakeplayer` in `commands/player.rs` and `model` in `commands/characters.rs`; both commands no longer in `LATER`; `World::all_named` |

## Why

- **The scenes speak through it.** Seven levels' cutscenes give Munro's lines and moves to
  `$fakeplayer` (20 `playdialog`, 14 `warpto`, 9 `anim` in the DLL task's count). Without it those
  lines were silent and `m1l1a`'s lift camera watched nothing.
- **No hiding needed.** The original hides the real player while the stand-in acts; ArenaVM
  draws no player body in first person.
- **A default model.** `fakeplayer` takes no model argument; the player's model is used when the
  level has one, and Munro's otherwise, since the scripts set the model next anyway.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1a-borg_sphere.drive arenavm --data <discs> --map m1l1a-borg_sphere --frames 200000`, without `ARENAVM_AIM`, with captures during the lift scene | The scene's camera follows the riders down the lift (`2fc2c6c`) |
| `--arena-script-check` | `fakeplayer` and `removefakeplayer` no longer counted as deferred |
| `scripts/check.sh` | Should pass; `2fc2c6c` records no gate run |

Unit tests `nobody_can_hurt_the_player_while_a_stand_in_plays_their_part` and
`the_player_takes_the_place_of_the_stand_in_as_it_goes` (`src/arena/script/acting/spawning.rs`) cover the later two rules. Known gaps: only `m1l1a`'s scene is recorded as checked. See
[level scripts](../architecture/level-scripts.md) and [characters on lifts](characters-on-lifts.md).
