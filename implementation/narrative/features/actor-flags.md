# Named actor flags and OTHER_DIED

## What

Since `eaeb098` each character carries a set of named flags, by the game's own flag names
(`gamex86.dll`'s table at `0x103b17e0`, read statically, never run). Before, the commands that set
them were counted as unknown and the conditions that read them were always false.

| Set by | Flag | Read by |
|---|---|---|
| `setactorflag <name> [0\|1]` | Any name; no argument or a non-zero one sets it, `0` (or `false`) clears it; names aren't case-sensitive | `ACTOR_FLAG <name>` |
| `setturretmode [0\|1]` | `turretmode` | `TURRET_MODE` |
| `disable [0\|1]` | `disabled` | `DISABLED` |
| `cripple [0\|1]` | `crippled` | `CRIPPLED` |
| `in_alcove [0\|1]` | `inalcove` | `IN_ALCOVE` |
| `notifyothersatdeath [0\|1]` | `notifyothersatdeath` | The character's death (below) |
| `flags +<name>` / `-<name>` | The entity flags (`notarget`, `god`, `blood`, …) kept in the same set | `notarget`: never picked as an enemy ([sight](sight.md)) |
| `setactorflag cannotuse 1` | `cannotuse` | The player's Use passes the character by |
| `setcheckconeoffiredistance <n>` | Not a flag: the character's cone distance (128 by default) | `IN_CONE_OF_FIRE` ([sight and the cone of fire](sight.md)) |

The commands work wherever the game gives them: a character's definition (its spawn commands), a
level script, or a state machine's entry commands. Two flags ArenaVM already kept as fields reach
them: `immortal` (or `god`) sets `Actor::immortal`, and `pushable` sets `Actor::pushable`. The flags
and the cone distance are kept in saves. Other entity flags (`blood`, `explode`, `die_gibs`) are
stored but nothing reads them yet.

**`OTHER_DIED`.** When a character with `notifyothersatdeath` dies, every other living character
of its kind is told: `OTHER_DIED` is true for it until its state machine next changes state, as
the game clears its state flags there (`0x100e9004`). Its kind is its definition's `name` (for
example a pistol Attrexian's `name` line). That the kind is the definition's `name`, not its
`actortype`, is read from the data: the Attrexians that set the flag are all `actortype "Friend"`
but share one `name`. Which characters are told is the DLL's (`0x100e7968`, called from the death
handler `0x100d6f2e`).

In `m1l1a` the Borg drones now hibernate in their alcoves and stop cycling their `CORE_FAILED`
state; the `m1l1a` drive still reaches `m1l1b` unchanged (`eaeb098`). The Borg boss's disabled and
crippled stages can now be reached through its script's `disable` and `cripple`; not yet played.

## How

1. **One command, one place.** `Actor::flag_command(name, args)` (`src/arena/actors/mod.rs`)
   answers whether `name` is a flag command and, if so, sets or clears the flag
   (`Actor::set_flag`) or the cone distance. `FLAG_ALIASES` maps the five one-flag commands to
   their flag names.
2. **Who calls it.** `give_body` for a definition's spawn commands and `acting::command` for a
   level script's (`src/arena/script/acting/commands.rs`), and a state machine's command in `brain.rs`;
   each falls back to it for a command it doesn't know.
3. **Conditions.** `Context::condition` reads `Actor::flag` for `TURRET_MODE`, `DISABLED`,
   `CRIPPLED`, `IN_ALCOVE` and `ACTOR_FLAG` (the name in its argument, lower case).
4. **Deaths.** `World::tell_others_of_death`, called when a character dies, sets
   `Brain::other_died` on every other living character with a brain whose `Actor::type_name`
   (the definition's `name`, lower case) matches. Entering any state clears it.
5. **Use.** The player's Use selection (`World::tick`) skips a character with `cannotuse`.

## Where

| File | Symbols |
|---|---|
| `src/arena/actors/mod.rs` | `Actor::flags`, `type_name`, `cone_distance`; `Actor::flag_command`, `set_flag`, `flag`; `FLAG_ALIASES`, `CONE_DISTANCE`; test `named_flags_come_from_every_command_that_sets_them` |
| `src/arena/script/brain.rs` | `Brain::other_died` (cleared on entering a state); the flag conditions; `is_enemy_of_mine` skipping `notarget`; a state machine's unknown command tried as a flag command |
| `src/arena/script/acting/bodies.rs`, `acting/commands.rs` | `give_body` and `command` passing flag commands on |
| `src/arena/script/world.rs` | `World::tell_others_of_death`; `cannotuse` in the Use selection |
| `src/arena/script/savestate.rs` | `ActorState::flags`, `cone_distance` (`#[serde(default)]`; older saves load with none and 128) |

## Why

- **The data uses them.** The state machines branch on `TURRET_MODE`, `DISABLED`, `CRIPPLED`,
  `IN_ALCOVE`, `ACTOR_FLAG` and `OTHER_DIED`, and the scripts and definitions set the flags
  (62 `flags` calls, mostly `+notarget`/`-notarget` on Borg drones and turrets). With the
  conditions always false, the drones' alcove branches and the boss's disabled stages never ran,
  and hidden drones were shot at.
- **The game's names.** The flag names come from the DLL's table, so a script's `setactorflag`
  name and a state machine's `ACTOR_FLAG` name meet without a translation table of ArenaVM's own.
- **Cleared on a state change.** The DLL zeroes a character's state flags when its state changes,
  so `OTHER_DIED` lasts exactly until the machine has reacted to it.

## How to test

| Test | Expect |
|---|---|
| Unit test `named_flags_come_from_every_command_that_sets_them` (`src/arena/actors/mod.rs`) | Pass: the kind from the definition's `name`; `setactorflag` on and off, not case-sensitive; the one-flag commands; `flags +notarget`/`-notarget`; `immortal` reaching its field; the cone distance; other commands refused |
| `ARENAVM_TRACE_STATES=all` in `m1l1a` | Drones settle in their alcoves instead of cycling `CORE_FAILED`, as `eaeb098`'s message reports |
| `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1a-borg_sphere.drive`, without `ARENAVM_AIM` | Reaches `m1l1b` as before (`eaeb098`) |
| `scripts/check.sh` | Should pass; `eaeb098` records unit tests and the drive, not a gate run |

Known gaps: `OTHER_DIED` isn't shown by a recorded run; the boss's disabled stages aren't played;
Hearing, alarms and hibernation came later (`0bac2d0`, [hearing and alarms](noise-alarms.md)).
`setactorflag immortal` and `pushable` reach their fields; since `84cc355` `immortal` stops health
at 1 rather than stopping harm (`nodamage` and `god` still stop it). See [actors](../architecture/actors.md#state-machines).
