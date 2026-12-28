# Enemy combat

## What

Since `5940b9d` and `574e002` characters fight as the game's data describes, not at a fixed rate,
and since `7a16948` the volley follows the game DLL's `TorsoAimAndFireWeapon` (`gamex86.dll`, read
statically, never run; `SetArgs` `0x10054d14`, Evaluate `0x10054ee4`, aim check `0x10054408`):

| Piece | What it does |
|---|---|
| Fire volleys | The torso behaviour `torsoAimAndFireWeapon` plays the volley the gameplay database's `Hold<weapon archetype>` object gives (`HoldMercPistol` for an archetype `MercPistol`): the pre-fire clip, the aim clip for a time between `AimTimeMin` and `AimTimeMax` (until the aim clip ends when neither is set) **and until there is a clear shot**, the fire clip until `ShotCount` shots are away or for a time between `FireTimeMin` and `FireTimeMax`, then the post-fire clip. Before `7a16948`: aim, then pre-fire, and the volley failed when the enemy left sight |
| Its four arguments | On/off, in order (`7a16948`): 1 fire even without a clear shot; 2 aim only, never fire (backing-away mercenaries' `( 0 , 1 )`); 3 start the volley again when it ends; 4 fail when aiming is over and there is no clear shot (teammates' `( 0 , 0 , 0 , 1 )`). Without 4, an enemy out of sight is aimed at until it shows. Before, the arguments weren't read |
| Fire rate | A weapon can't fire again until the clip of its own definition that carries the `shoot` event has run, so a character clip that asks for a shot every frame (`every fire`) fires at the weapon's rate |
| Spread | A bullet strays by up to the hold's `spreadx` and `spready` in units at the end of its range (since `42a33d3`; before, a scale of 0.0002 radians a unit was assumed); enemy projectiles fly straight; a sniper's spread starts at `InitialSpreadX` and narrows by `SpreadMultiplier` a shot down to `spreadx` |
| Hits | A bullet hits when its line meets a box 32 units wide and 92 tall standing on the target's origin (**assumed**) before a wall and within the weapon's range; a weapon's `bulletcount` pellets each go their own way |
| Group attack | A state machine's `groupattack` gives the character's enemy to everyone in its group (`setgroupid`) who has none; they keep it while it lives, in sight or not |
| Node sets | A character with a node id (`setnodeid`, a map key or a script command) uses only helper nodes whose `nodeid` is the same, or that have none (**inferred** from the maps) |

`ARENAVM_TRACE_WEAPON` also prints each character's shot: `npc shot <time> <id> <name> <weapon>`.

Before, the torso behaviour looped the character's fire clip and each shot hit on a fixed 50%
roll. Clips such as the mercenary shotgun's ask for a shot on every frame, so one mercenary fired
about 20 shots a second. Measured with `ARENAVM_TRACE_WEAPON` and `ARENAVM_GOD`: the engaged
mercenary in `ent-training_weap1` fired **243 shots in 12 s before and 41 after** (bursts of five
0.2 s apart, about 1.7 s between bursts); the Romulans at `m2l2`'s barracks panel fell from
**about 9 shots a second to 1.2** between them. `groupattack` was ignored and `setnodeid` was a
deferred command, so in that lesson only the nearest mercenary engaged and the rest could take any
combat node in range.

Skill doesn't change enemies: the database's only skill table is `SkillLevel-PlayerDamage`
([skill levels](skill-levels.md)).

Later commits changed more of a fight: characters' fire follows these rules together with
[dodging and blocking](dodging-blocking.md), [projectiles](projectiles.md), and
[fighting spots](decision-rules.md).

## How

1. **The hold.** `acting::weapon_info` reads an actor weapon's definition once (`read_weapon`):
   its `archetype`, `bulletcount` (`Weapon::bullets`), and `Weapon::refire`, the length of the
   clip whose events include `shoot`. `Hold::read` then looks up `Hold<archetype>` in
   `World::gameplay` and keeps its clip names, times (-1: none), `ShotCount`, `spreadx`/`spready`,
   `InitialSpreadX` and `SpreadMultiplier`. A weapon with no hold plays `<weapon>_fire` once.
2. **The volley.** While the torso behaviour is `torsoAimAndFireWeapon` and the character has an
   enemy, in sight or not, `Context::volley` turns the character to it and steps `Volley` through
   its phases; with no enemy the behaviour fails (**assumed**). `VolleyArgs::read` takes the four
   arguments. `first_phase` starts with `Phase::PreFire` when the hold has a pre-fire clip and the
   volley will fire, otherwise with `Phase::Aim`. Aiming plays the aim clip for the aim time (or,
   with no aim time, until the clip ends, `Volley::wait_clip`), and `aim_check` then ends it only
   with a clear shot, a line from the character's eyes to the enemy's middle or top
   (`Context::line_clear`, the shot test of `CAN_SHOOT_ENEMY` in the DLL, **derived**), or with
   argument 1; with neither it fails under argument 4 and otherwise keeps aiming. With argument 2
   aiming starts over and never ends while the state lasts. Then `Phase::Fire` and `PostFire`; at
   the end, argument 3 starts the volley again from the beginning. A phase whose clip the
   character lacks, or whose time is none, is passed over. In `Fire` the clip is played once and again until `ShotCount`
   shots are counted on `Actor::shots` (or plays reach it), or until the fire time is up, cutting
   the clip short; with neither, once. With no fire clip at all one shot goes at once, at most one
   a second (**assumed**). After post-fire the behaviour succeeds (unless it repeats); a failed aim
   ends it even when it repeats; a new state or torso behaviour starts a fresh volley.
3. **A shot.** The fire clip's `fire` event (`acting::clip_events::apply_event`) calls `brain::fire`. It
   returns false while `World::time` is before `Actor::weapon_ready`; otherwise it sets
   `weapon_ready` to now plus `refire`, counts the shot, prints it under `ARENAVM_TRACE_WEAPON`,
   plays the weapon's sound, and aims from 56 units above the character's origin (`HEIGHT`) at the
   same height on the target.
4. **Spread.** With `InitialSpreadX` above `spreadx`, `Actor::spread_now` starts there and is
   multiplied by `SpreadMultiplier` each shot, never below `spreadx`; `spready` scales with it.
   A bullet ends a random amount off within ± spread, in units, at the end of its range
   (`arsenal::stray`, since `42a33d3`); a projectile flies straight.
5. **Projectile or bullets.** A weapon with a projectile launches it along the spread direction
   (`arsenal::launch`). Otherwise each of `bullets` pellets is swept against the world
   (`shot_sweep`) to its range, and hits if `arsenal::ray_box` meets `TARGET_BOX` round the
   target's origin before that; the damage of every pellet that hit is dealt in one
   `World::hurt`. The weapon's firing effects show the last pellet's line (`fx::weapon_fire`).
6. **Group attack.** `groupattack` (`Context::group_attack`) gives the enemy to every live
   character with AI and a brain whose `setgroupid` key matches and who has no enemy, marking it
   `Brain::told_enemy`. `look_round` keeps a told enemy while it lives, however far; otherwise an
   enemy beyond 1.5 times the vision distance is dropped. `clearcurrentenemy` and `forgetenemies`
   clear both.
7. **Node sets.** A script's `setnodeid` is kept as the entity's `setnodeid` key, as a map gives
   it (`commands/characters.rs`). `Context::node_id` reads it and `Nav::helper` takes only nodes whose
   `Node::id` (the node's `nodeid`) is 0 or the same, for `work`, patrol and the
   `VALID_…_NODE_IN_RANGE` conditions. Lift nodes (`Nav::lift_node`) aren't filtered.

```mermaid
flowchart TD
    GDB["gameplay.gdb: Hold + archetype object"] --> HR["Hold::read"]
    WD["actor weapon definition:<br/>archetype, bulletcount, shoot clip"] --> RW["read_weapon → Weapon<br/>bullets, refire, hold"]
    HR --> RW
    TB["torsoAimAndFireWeapon,<br/>an enemy (VolleyArgs)"] --> V["Context::volley"]
    RW --> V
    V --> PF["PreFire (unless aim only)"] --> A["Aim: AimTime, then a clear shot<br/>(or arg 1; arg 4 fails)"] --> F["Fire: ShotCount or FireTime"] --> PO["PostFire → success<br/>(arg 3: again)"]
    F --> EV["clip event fire"]
    EV --> FI["brain::fire: weapon_ready? refire"]
    FI --> SP["spread in units at the range<br/>(narrowing: spread_now)"]
    SP --> PR["projectile: arsenal::launch"]
    SP --> BU["each pellet: shot_sweep,<br/>ray_box vs TARGET_BOX"]
    BU --> H["World::hurt (summed damage)"]
    GA["groupattack"] --> GR["same setgroupid, no enemy:<br/>enemy, told_enemy"]
    NI["setnodeid (map or script)"] --> NH["Nav::helper: nodeid same or 0"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/brain.rs` | `Hold` (`read`), `Volley` (`wait_clip` since `7a16948`), `Phase`, `Context::volley`, `between`; `VolleyArgs`, `first_phase`, `aim_check`, `Aimed` (since `7a16948`), `Context::line_clear` (since `2fc2c6c`); tests `volley_arguments_are_four_switches_in_order`, `pre_fire_comes_before_aiming_unless_only_aiming`, `aiming_ends_only_with_a_clear_shot`; `fire` (now returns whether it fired); `TARGET_BOX` (32 × 92); `Context::group_attack`, `node_id`, `look_round`; `Brain::told_enemy` |
| `src/arena/script/acting/carrying.rs`, `acting/clip_events.rs` | `Weapon` (`archetype`, `bullets`, `refire`, `hold`; `accuracy` removed), `read_weapon`, `weapon_info`; the `fire` clip event in `apply_event` |
| `src/arena/actors/mod.rs` | `Actor::weapon_ready`, `shots`, `spread_now` |
| `src/arena/actors/nav.rs` | `Nav::helper`'s `node_id` argument; `Node::id` from `nodeid` |
| `src/arena/script/world.rs` | `setnodeid` kept as a key with `setgroupid` (no longer deferred) |
| `src/arena/script/arsenal.rs` | `ray_box`, `launch` (used for characters' shots) |
| `src/arena/gameplay.rs` | `Gameplay::object`, `Object::text`, `number` |

## Why

- **The data says how often.** `gameplay.gdb` has a `Hold` object for each actor weapon, and the
  actor weapon definitions have their own firing clips with a `shoot` event. Between them they
  give the rhythm of a fight; a loop of the fire clip with a fixed hit chance gave neither, and
  left fights in the open over in seconds.
- **The weapon's own clip as the rate.** Character clips such as `every fire` ask on every frame;
  the weapon's clip is the only thing in the data that says how long a shot takes.
- **The spread is in units.** The data gives `spreadx`/`spready` with no unit; the DLL adds them
  in units at the end of the bullet's range, so a mercenary's shotgun strays up to 17 degrees
  where the assumed scale gave 3 (`42a33d3`).
- **The target box is assumed.** 92 is the player's standing height and 32 the width shots at
  characters use; a bullet that passes beside the target misses, as the spread intends.
- **The arguments are the game's.** The state machines pass `torsoAimAndFireWeapon` numbers the
  data doesn't explain (280 uses in 45 files). Their meaning, and that pre-fire comes before aiming
  and aiming waits for a clear shot, were read from the game DLL (`DLL_TASKS.md` T-01): retreating
  mercenaries aim without firing, and teammates give up a volley they can't land.
- **Group attack keeps the enemy.** The group is told where the enemy is, so its members keep it
  out of sight; without that they dropped it at once and stood still.
- **Node sets.** Each placed character in `ent-training_weap1` has its own `setnodeid` and the
  helper nodes near its post carry the same `nodeid` (101 to 106). Read so, the pistol mercenaries
  hold their own posts and the shotgun mercenaries' combat package brings them to the player, as
  the lesson appears meant to; that this is the rule is **inferred**.

## How to test

| Test | Expect |
|---|---|
| Unit test `hold_comes_from_the_weapons_archetype` (`src/arena/script/brain.rs`) | Clip names, aim and fire times (-1 as none), no pre-fire, `ShotCount` 3 and the spread read from a `HoldMercPistol` object; a weapon with no hold fires `<name>_fire` once |
| Unit tests `volley_arguments_are_four_switches_in_order`, `pre_fire_comes_before_aiming_unless_only_aiming`, `aiming_ends_only_with_a_clear_shot` (`brain.rs`) | Pass: each argument switches one thing; pre-fire first unless aiming only; aiming ends only once its time is up and the shot is clear, fires anyway with argument 1, fails with argument 4 |
| Unit test `helpers_are_chosen_by_kind_range_and_who_holds_them` (`src/arena/actors/nav.rs`) | A node with the character's node id is taken; one with another's isn't |
| `ARENAVM_GOD=1 ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map ent-training_weap1 --frames N`, counting `npc shot` lines over 12 s | About 41 shots from the engaged mercenary, in bursts of five 0.2 s apart (243 before `5940b9d`) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m2l2-sfa.drive` with `ARENAVM_TRACE_WEAPON=1`, at the barracks panel | About 1.2 shots a second between the wave's Romulans (about 9 before) |
| The lesson part of `scripts/drives/ef2/ent-deck8-visit1.drive`, from `--map ent-training_weap1` with the rifle given (`ARENAVM_GIVE`), no god mode | The shotgun mercenaries come to the player; the route finds the three pistol mercenaries at their posts; all six die and the level changes to `ent-deck8` (73 s at `574e002`) |
| `scripts/check.sh` | Passes |

`5940b9d` was checked with the shot counts above, its unit test and the gate; `574e002` with the
lesson drive, the extended nav test and the gate; `af83148` with the whole `m2l2` drive to
`ent-deck8`, no god mode ([drive routes](drive-routes.md)). `7a16948` names its unit tests only; no run of a
fight is recorded for it. Characters' sight, which picks the enemy, is on its own page:
[sight and the cone of fire](sight.md).
