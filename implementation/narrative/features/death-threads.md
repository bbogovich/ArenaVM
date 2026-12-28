# Death threads and spawning

## What

Fights that a script counts now end. A character's death runs its `killthread`; when the last
living member of a group dies, the group's `groupdeaththread` runs. Spawners (`func_spawn`) can be
set up from a script and told to `spawnnow`, which spawns at once and gives the script the new
character. Things that are not characters can also set something off when destroyed
(`triggerondeath`), remove what they name (`killtarget`) and travel a spline path
(`followpath`).

Scripts can also kill and hurt directly. Since `ad05f01` `suicide` kills the character it is
aimed at (`m4l1a`'s barricade Attrexian, whose death the next scene waits for); since `e99c0bd`
`hurt <amount>` and `kill` damage whatever they are aimed at, the player included (`m4l1a`'s air
supply hurts the player in growing steps when it runs out, then kills them). Before, none of the
three was a command, so the barricade scene waited for good and the player lived on with no air.

Since `510dc08` a group's death thread belongs to the group, not each member (`0x100bb4a0`);
before, `m11l3a`'s steam vents never went out. Script objects lose health only after
`handlesdamage` and are never removed at none by the engine (**assumed**, `31f90b6`); `nodamage`,
`takedamage` and `notouch` work (`8d28cd0`). A spawner does not fire its target, and
`func_spawnoutofsight` does nothing while the player can see its spot (`aac0f18`).

## How

1. **Kept as keys.** `killthread`, `setgroupid` and `groupdeaththread` from a script are stored as
   the entity's keys, exactly as a map gives them, so map-set and script-set values behave the
   same. A group id is stored as a whole number (`4.0` becomes `4`). `Ent::key` reads keys
   case-insensitively, since maps write them in any case (`spawnTargetName`).
2. **Death.** In `World::hurt`, a character dies when its health first drops to zero or below
   (`was_alive` and now not), whether or not it has a state machine. Its brain, walk and turn
   stop, it stops being solid, a `death…` clip is queued, and `World::died` runs.
3. **`World::died`** starts the character's `killthread`. If it has a group id, it looks at every
   character with the same id; if none is still alive and present, it starts the group's
   `groupdeaththread`, taken from the last member that was given one. A character already dead
   does not die again. One who died with no `killthread` named (`Actor::unheard_death`) runs the
   one a script names afterwards, once (**assumed**, #38): m6-deck8 names it 0.05 s after its
   spawn, by when a shot may have killed him. Saves keep it.
4. **Spawners.** `modelname` and `spawntargetname` set the spawner's keys. `setspawnkeyvalue key
   value`, `setspawngroupid`, `setspawngroupdeaththread` and `setspawnmasterstatemap` store
   commands under keys prefixed `spawnkey:` (`SPAWN_KEY`); the last three become `setgroupid`,
   `groupdeaththread` and `statemap`.
5. **`acting::spawn_from`** (used by a fired spawner and by `spawnnow`) loads the model, adds an
   `actor` at the spawner's origin and `angle` with the spawn target name, gives it a body when
   the model has a skeleton, then sends it each `spawnkey:` command as if a script had said it.
   Since `425d449` a model with no skeleton that is an item (`pickup_of`) is spawned too: class
   `item`, not solid, with its pickup; since `09d4e3d` it is drawn (`show_prop`;
   [rendering](../architecture/rendering.md#models-made-in-play)), and `modelname` is read from
   inside `models/`, as scripts write it. A spawner's `spawneffectname` is kept
   and played on the new entity as a `displayeffect`. `spawnnow` returns the new entity, or
   `NULL` when there is no model, or the model is neither skeletal nor an item.
6. **Destroyed triggers.** A trigger with `triggerondeath` set (not `0`) and a durability is not
   fired by touch, and the visit check does not walk into it. When damage takes its durability
   to zero it fires (thread and targets) and is removed. Anything fired with a `killtarget` key
   removes every entity with that name.
7. **`followpath`** on a thing that is not a character starts it along the spline chain from the
   named path node (`World::chain_nodes`), sampled each tick at the nodes' speeds; it stops at
   the end. Characters follow paths too since `578ec73`: see
   [actors](../architecture/actors.md#paths).
8. **`nouse`** clears an entity's use thread.

```mermaid
flowchart TD
    H["World::hurt(target, amount)"] --> A{"character?"}
    A -->|no, has durability| DU{"durability ≤ 0?"}
    DU -->|"triggerondeath"| F["fire: thread, targets, killtarget"] --> RM["removed"]
    DU -->|otherwise| TH["start its thread"] --> RM
    A -->|yes| D{"health was > 0,<br/>now ≤ 0?"}
    D -->|yes| DIE["stop brain and walk; death clip"] --> DD["World::died"]
    DD --> KT["killthread"]
    DD --> G{"setgroupid, and none<br/>of the group alive?"}
    G -->|yes| GT["groupdeaththread"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::died`, `Ent::key`, `Ent::triggers_on_death`, `Ent::follow`; `killthread`, `setgroupid` in `commands/characters.rs`; `groupdeaththread`, `modelname`, `spawntargetname`, `setspawn…`, `spawnnow` in `commands/groups.rs`; `followpath` in `commands/movement.rs`; `nouse` in `commands/triggers.rs`; `hurt` and `kill` in `commands/damage.rs` (`World::hurt_at`, a kill as 100,000 damage, since `e99c0bd`); `killtarget` in `World::fire_one`; path following in `World::tick` |
| `src/arena/script/acting/commands.rs`, `acting/harm.rs`, `acting/spawning.rs`, `acting.rs`, `acting/bodies.rs` | `suicide` in the character commands (`World::hurt_at` for the character's whole health, since `ad05f01`); `World::hurt`, `spawn_from`, `run_spawners`, `SPAWN_KEY`, `show_prop` |
| `src/arena/actors/mod.rs`, `src/arena/script/savestate.rs` | `Actor::unheard_death` and its saved field |
| `src/arena/script/mod.rs` | `fight_check`; `visit_level` with `ARENAVM_VISIT_FIGHT` |

## Why

- **Same as the map.** The game's maps give these as entity keys; storing script commands as the
  same keys means one death path serves both, and saves keep them with the other keys.
- **Death on the first drop to zero.** Before `9e535cd` only a character with a state machine
  died, and a script's `killthread` was accepted and dropped, so weapon-training and wave fights
  never ended. Counting the transition, not the value, stops a corpse dying twice.
- **The last group thread told wins.** Any member may carry the group's thread; the engine has no
  other source for which one the game prefers (**inferred**).
- **Spawned characters hear their keys as commands.** `setspawnkeyvalue` names script commands;
  replaying them on the new character avoids a second list of what a spawn may be given.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_script_sets_death_threads_and_the_last_of_a_group_runs_the_groups` (`src/arena/script/acting/commands.rs`) | `killthread` once; the group's thread only when the last dies; no second death |
| Unit tests `a_death_thread_named_too_late_runs_once` (`acting/commands.rs`) and `a_dead_character_still_owed_its_thread_is_saved_so` (`savestate.rs`) | A thread named after the death runs once, also after a load; none after one has run |
| Unit test `spawnnow_gives_the_spawner_s_character_with_its_name_and_commands` (`src/arena/script/acting/spawning.rs`) | `NULL` with no model; then a named actor at the spawner with its spawn keys |
| Unit test `a_thing_follows_a_path_to_its_end_and_a_trigger_breaks_when_shot` (`src/arena/script/commands/movement.rs`) | Half way at 0.5 s, at the end at 1 s; a `triggerondeath` trigger ignores touch, fires when shot and removes its `killtarget` |
| `arenavm --data <discs> --arena-fight-check ent-training_weap1` | Ends with `level ends:` (also `_weap2` to `_weap4`) |
| `ARENAVM_VISIT_FIGHT=1 arenavm --data <discs> --arena-visit-check secret1` | `reached its exit` (also `secret3`, `m6-deck1_bridge_redalert`) |
| `ARENAVM_AIM=1 ARENAVM_FIRE=1 arenavm --data <discs> --map ent-training4 --frames N` | Both waves of targets are shot and play continues to the next level |
| `m4l1a-attrexian_station` from the escort save, waiting in the decompression hallway | The player dies once the 35 s of air run out; pressing the stop panel in time stops the countdown (at `e99c0bd`) |
| `scripts/drives/ef2/m4l1a-attrexian_station.drive` | The barricade Attrexian dies by `suicide` and the weapon dude's scene follows (at `ad05f01`) |

Introduced in `9e535cd` ("Death threads, group death threads and spawnnow work from scripts");
`triggerondeath`, `killtarget` and `followpath` in `7e1b76e`. After 0.8.6.
