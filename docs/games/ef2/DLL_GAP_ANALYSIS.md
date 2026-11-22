# Elite Force II: character and script gaps, checked against the game DLL

November 2026. What ArenaVM's characters and level scripts still do differently from the original
game, with each gap checked against the original game logic (`gamex86.dll`) where that was possible.

## Method and ground rules

- **Source of truth.** EF2's game logic lives in `gamex86.dll` (4.7 MB, SHA-1
  `9832e6b5bbb40ffe4e44779ce7662f370f102048`). It isn't a loose file on the discs: it sits
  compressed inside `Disk 1/Setup.exe`, and was recovered by inflating the installer's raw deflate
  streams (the installer was never run). It is kept with the player's data, outside the repository.
- **Static reading only.** The DLL was disassembled (`llvm-objdump`) and decompiled (Hopper 5) and
  read. It was never run, and no code is copied into ArenaVM. This page records addresses,
  constants and what the code does, in our own words. Ritual's source in the disc's `code/`
  folders is still never read.
- **Confidence.** *Read* means the logic was followed in the disassembly, including branch
  directions. *Derived* means it was inferred from the shape of the code, names and documentation
  strings, but not followed line by line. *Open* means not yet read.
- **Tables recovered** (kept private with the DLL, regenerable with the scripts beside it):
  - All 1,290 script events, with argument formats, argument names and Ritual's own one-line docs.
    They come from the static `Event(name, flags, format, argnames, doc)` constructors.
  - The actor conditional table: 166 conditions and their handlers, at `0x103b31b0`, as
    name/function pairs.
  - The actor flag names: a table of 32-byte names at `0x103b17e0`, where index = flag number.
  - `gi` imports. The game's copy of the engine interface is at `0x104d4840`. Slot 6 (`+0x18`) is
    `Error(level, fmt, …)`, used 3,596 times.

## Done since this analysis

Named actor flags (finding 1), the `OTHER_DIED` broadcast (2), the cone of fire (3) and
`flags ±notarget` (section 6). How ArenaVM does them now:

- **One named flag set per character.** It uses the DLL's flag names and is kept in saves. Seven
  routes write it: `setactorflag`, `notifyothersatdeath`, `setturretmode`, `disable`, `cripple`,
  `in_alcove` and `flags +x/-x`, whether they come from a TIKI definition, a level script or a
  state machine's entry commands. `setcheckconeoffiredistance` sets the cone distance.
- **Conditions now read it.** `TURRET_MODE`, `DISABLED`, `CRIPPLED`, `IN_ALCOVE` and `ACTOR_FLAG`.
- **`OTHER_DIED`.** It holds from a death of the same kind (the definition's `name`) until the
  character's machine next changes state.
- **`IN_CONE_OF_FIRE` and `IN_PLAYER_CONE_OF_FIRE`.** They follow the strategos rule: yaw only,
  ±5°, 128 or the set distance.
- **`notarget`.** A character with it is never picked as an enemy.
- **`cannotuse`.** A character with it doesn't answer the player's Use.

Still to confirm: whether the cone test also compares pitch. The DLL normalises three angles, so
treat the yaw-only reading as *derived*.

The remaining work is queued in [DLL_TASKS.md](DLL_TASKS.md).

## How ArenaVM compares, in one table

How often the NPC state machines (`.st`/`.ai`, without the player's) use each table condition that
ArenaVM does not evaluate:

| Condition | Uses / files | ArenaVM | Original (DLL) | Confidence |
|---|---|---|---|---|
| `OTHER_DIED` | 158 / 21 | always false | Actor state flag `0x100`. Set on every actor sharing the dying actor's type string (`+0x938`) when the dying actor has `notifyothersatdeath` (actor flag `0x12`) | Read |
| `LEFT_CLEAR`, `RIGHT_CLEAR`, `REAR_CLEAR` | 97, 95, 1 | always true | A trace to the side for the distance given as the condition's argument (`0x100f4ad4` → `0x100f51c4`) | Derived |
| `ENEMY_CAN_SEE_CURRENT_NODE` | 78 / 10 | always false | Trace from the actor's current helper node to the enemy (the player's eye, or another actor's centre). True when the trace fraction exceeds 0.95 (`0x100f973c`) | Read |
| `IN_CONE_OF_FIRE` | 77 / 34 | always false | Actor flag `0x46`, set every think by the actor's `DefaultStrategos` (see below) | Read |
| `TURRET_MODE` | 41 / 31 | always false | Actor flag `0x3e`, set by `setturretmode` or `setactorflag turretmode` | Read |
| `IN_PLAYER_CONE_OF_FIRE` | 17 / 2 | always false | Actor flag `0x47`, set with `0x46` when the one aiming is the player and is under 128 units away | Read |
| `DISABLED`, `CRIPPLED` | 16, 6 | always false | Actor flags `0x44` and `0x4e`, set by the `disable` and `cripple` events (the m1l3 boss script) | Read |
| `IN_ALCOVE` | 1 | always false | Actor flag `0x45`, set by `in_alcove` or `setactorflag inalcove` (38 times in the Borg anim TIKIs and m1l1a) | Read |
| `NO_PATH` | 13 / 4 | always false | Actor state flag `0x400`, set by the steering/path code (`0x10169940`) when a path fails | Read (setter only) |
| `ACTIVATION_DELAY_DONE` | 12 / 10 | always true | Paired with `setactivationdelay` (unimplemented, 12 calls) | Derived |
| `INCOMING_PROJECTILE`, `ENEMY_PROJECTILE_CLOSE`, `INCOMING_MELEE_ATTACK` | 20, 16, 23 | always false | Set from the `projectileclose` event and the attacker's side | Open |
| `NOISE_HEARD`, `ACTOR_FLAG`, `WEAPON_IS_MELEE`, `DAMAGE_THRESHOLD_EXCEEDED`, `CURRENT_NODE_COVERTYPE`, `HEALTH_PERCENT_IN_RANGE`, `REQUESTED_POSTURE`, and 9 more with fewer than 10 uses | – | always false (except `POSTURE_ANIM_DONE`, always true) | Handlers listed in the private table | Open |

ArenaVM evaluates the other 45 table conditions that NPCs use.

**Not a gap.** ArenaVM's evaluator also has arms for `PLAYER_NEAR_ME`, `AT_NODE`, `CHANGE_NODE`,
`COUNT_MAX_REPEATS`, `COUNT_MAX_RETREAT_ATTEMPTS`, `COUNT_STRAFE_REPEATS`, `LAST_STRAFE_SUCCESS`,
`STAND`, `DUCK`, `FAST_DUCK` and `FAST_STAND`. None of them is a condition: they are `$define`
constants (`$PLAYER_NEAR_ME$` is `128`), variable names for `CHECK_VAR_TIME_DIFFERENCE`, or posture
names given to `REQUESTED_POSTURE`. Those arms are dead code. The original treats an unknown
condition as fatal: the parser (`0x101a18e7`, `0x101a1d22`) calls `gi.Error(ERR_DROP, "%s: Unknown
condition '%s' on line %d.")`. So the shipped data contains no unknown condition names, and an
unknown name in ArenaVM is our parser's fault, never the data's.

## Findings in detail

### 1. Actor flags set by name are dropped (largest single gap)

ArenaVM handles `setactorflag` as bookkeeping and does nothing with it. In the original it sets one
of about 100 named actor flags, and seven table conditions only read those flags. The data does set
them:

| Set in data | Calls | Read by |
|---|---|---|
| `notifyothersatdeath` (the event; flag `0x12`) | 45 (Attrexian and other ally aidata TIKIs) | `OTHER_DIED` on the others |
| `setactorflag inalcove 1/0` | 42 (`borg-male-anims.tik`, `borg-female-anims.tik`, m1l1a) | `IN_ALCOVE` |
| `setactorflag cannotuse 1/0` | 18 (m4l1a, m4l1b, m4l2b) | The player's Use on that actor |
| `setactorflag disabled 0`, `crippled 0` | 11 (Borg boss state machines) | `DISABLED`, `CRIPPLED` |
| `disable ( 1 )`, `cripple ( 1 )` | 4 (`m1l3-borg_boss.scr`) | `DISABLED`, `CRIPPLED` |
| `setturretmode ( 1/0 )`, `setactorflag turretmode 1` | 6 (m1l1c, m7l1a, m7l1b, m7l2b, m8l1b) | `TURRET_MODE` |
| `setactorflag attackingenemy`, `updatehatebasedonattackers`, `updateactionlevel`, `canhealother`, `cannotfreeze`, `meleeallowed`… | about 40 | Various |

**Effect.** The m1l3 Borg boss's script disables and cripples it, but its `DISABLED` and `CRIPPLED`
transitions can never fire. Together with adaptive armour (finding 5), that is the most likely
reason KNOWN_ISSUES records the boss falling in about 15 s with its nodes never needed. Turret-mode
Attrexians in mission 7 never take their turret states.

**Recommendation (engine).** Keep a flag set per actor, keyed by the DLL's names. Make
`setactorflag`, `notifyothersatdeath`, `setturretmode`, `disable`, `cripple` and `in_alcove` write
to it, and have the table conditions read it. This is the general Übertools actor mechanism, not a
level special case.

### 2. `OTHER_DIED`: telling the others about a death

*Read*, at `0x100d6f2e` (the death handler) → `0x100e7968`. When an actor dies with flag `0x12`, the
DLL walks the global actor list (`0x104e6f00`/`0x104e6f04`). It sets state flag `0x100` on every
actor whose type string at `+0x938` equals the dying actor's. The event's own documentation says
"notify other actors of the same type when killed". The setter (`0x100e8dd0`) ORs the bit into
`state_flags` (`+0x5a8`). It then walks a container on the actor (`+0x914`/`+0x918`), probably
passing the bit to linked parts or group members (*derived*).

**Open.** Which event writes `+0x938` (`actortype` or the actor's name), and when the bit is
cleared. `0x100e900f` zeroes the whole word, which is probably the start of each think or state.

### 3. Cone of fire (`IN_CONE_OF_FIRE`, `IN_PLAYER_CONE_OF_FIRE`)

*Read*, at `0x102d9410`, called every think from `DefaultStrategos` (`0x102dacc3`, constructor
`0x102d7f20`). Each actor clears flags `0x46` and `0x47`, then walks a sentient list
(`0x104e6e80`/`0x104e6e84`). The list is probably the team or sentient list (*open*). For each
other entity:

1. Skip it if it is at or beyond the check distance, `+0x1c` on the strategos. That defaults to
   **128** and is set per actor by `SetCheckConeOfFireDistance`. The data sets 512, 1024 and 2048
   for the crab, the commander and the Idryll saboteur.
2. Take the aim: the player's view angles (`+0x548`), or another actor's current aim.
3. Work out the yaw from it to this actor. If the difference (normalised to ±180) is within
   **[−5°, +5°]**, set `inconeoffire` (`0x46`). If the aimer is the Player and is under **128**
   units away, also set `inplayerconeoffire` (`0x47`). Stop at the first match.

**Effect in ArenaVM.** Teammates' state machines step out of the player's line of fire through
`IN_CONE_OF_FIRE` in 34 files. ArenaVM fakes this with its own `in_the_way` test (96-unit
sidestep, assumed), only where `IN_THE_WAY` is used. Matching the DLL replaces an assumption with
the real rule.

### 4. Behaviours

| Behaviour | Uses | ArenaVM | DLL |
|---|---|---|---|
| `watchEntity ( 1 , 15 , "shuffle" , 0 , "idle_weapon_legs" )` | 356 | Faces the enemy; arg 1 = seconds; the rest ignored | *Read.* `SetArgs` (`0x100579f0`, class registered at `0x10057eb0`): arg 1 float → `+0x58`, arg 2 float → `+0x5c`, arg 3 string → turn clip, then two more. Begin (`0x10056c90`) turns arg 1 > 0 into an end time; Evaluate (`0x10057e20`) succeeds once it has passed. **So arg 1 is a duration in seconds: ArenaVM is right.** The target comes from the actor's enemy manager (`+0xc24`), the current enemy: **right**. Not modelled: the turn clip (`"shuffle"`) and the standing clip (arg 5). Arg 2 (15) is probably the turn threshold (*open*) |
| `rotateToEntity`, `circleStrafeEntity`, `strafe`, `investigate`, `useAlarm`, `leapToEnemy`, `gotoHelperNodeNearestEnemy`, `(animated)teleportToPlayer/Position`, `hibernate`, `watch` | 1–11 each | No-ops (or face the enemy) | Each is a class with its own `SetArgs`; the same lookup (class string → registration → response table → `args` handler) finds them. *Open* |
| `snipeEnemy ( 2.0 , 1.85 , 20 , 20 , 20 )` | 2 | Aims arg 1 s, then one shot (assumed) | *Open* |

### 5. Adaptive armour is in the DLL, not in the data

KNOWN_ISSUES said the rules "aren't in the data, so any rule would be invented". They are in the DLL:

- `AdaptiveArmor` is a class (registered at `0x10126244`, constructor `0x10123f80`, response table
  `0x103b4120`). Its constructor loads three shield effects, `fx/fx-borg-sheild-01` to `-03.tik`.
- The cvar `g_armoradaptionlimit` defaults to **300** (`0x1021f820`).
- **Per hit** (*read*, `0x10124eb8`). A global table keeps one entry per means of death: damage so
  far and an "adapted" mark. Each hit adds its damage to its means of death and stores the running
  total in a game variable (`0x101249c0`). When the total reaches the limit for the first time, the
  entry is marked adapted and `enemyadapted` is sent to every actor (the Borg's "we have adapted"
  context dialog).
- **Across levels** (*read*, `0x10124ac0` → `0x10124a10`). When loading, the totals for `phaser`,
  `vaporize`, `comp_rifle` and `vaporize_comp` are read back from their game variables. Any at or
  over the limit start adapted. So adaptation persists through the campaign, and only those four
  means of death adapt.
- **Open.** What an adapted hit does (whether the damage is absorbed fully or cut, and the shield
  effect), and `cleararmoradaptions` and `loadadaptiondata`.

**Recommendation (per-game rules).** This is EF2 game design, not a general mechanism. It belongs in
an EF2 rules module: the four tracked means of death, the 300 limit, the game-variable persistence
and the `enemyadapted` broadcast. The engine supplies only the hook, an armour type that sees each
hit.

### 6. Script commands not implemented

`--arena-script-check` (90 s per level, all 85) lists 61 commands. With the DLL's own documentation:

| Command | Calls | DLL format and meaning |
|---|---|---|
| `flags` (from state machines and scripts) | 62 | `SSSSSS`: `+`/`-` flags `blood`, `explode`, `die_gibs`, `god`, `notarget`… Mostly `+notarget`/`-notarget` on Borg drones, so drones scripts hide from targeting can still be targeted and shot at |
| `noise` | 19 | Several classes share the name, so the meaning depends on the receiving class (the first one found is a rock's bounce sound) |
| `getnextentity` | 16 | `@ee`: returns the next entity with the same name. Needed for scripts that loop over same-named entities |
| `followcombatrange`, `followcombatrangemin` | 15, 10 | `f`: the "close enough" range, and its minimum, while following in combat |
| `weather` | 13 | `sf`: weather type and intensity |
| `setactivationdelay` | 12 | `f`: actors wait this long before acting; pairs with `ACTIVATION_DELAY_DONE` |
| `allowfall` | 11 | `B`: the actor ignores falls when moving; also actor flag `allowfall` |
| `attachanim` (state machine) | 10 | `ss`: plays a clip on an entity attached at a tag |
| `addcustomthread` | 9 | `ss`: thread type, thread name |
| `playerviewangles` | 9 | Sets the player's view angles, `[0,360]` for each |
| `touchtriggers` | 7 | `B`: whether the entity touches triggers |
| `immortal` (state machine) | 6 | `b`; also actor flag `immortal` |
| `putawayweapon`, `addrosterteammate1-3`, `attach`, `handlesdamage`… | 2–8 | See the private event table |

The other 46 commands ArenaVM defers (8,148 calls, `alias` and `light_lightstyle` the most used)
were not re-checked here.

### 7. Assumed values still to check against the DLL

| ArenaVM assumption | Where | DLL lead |
|---|---|---|
| Teammates stop 40 units from the player | `brain.rs` walk | `followrange`/`followrangemin` defaults in the Actor constructor |
| `Work` with no node `wait` lasted 4 s (fixed, T-04: it now works on until the script moves it on) | `brain.rs` `NodeWork` | The `Work` behaviour class |
| `RANGE`, `PLAYER_RANGE` and others default to 256 with no argument | `brain.rs` `condition` | Every data use gives an argument; a missing one is a data error in the original |
| Sidestep 96 units for `movefromconeoffire` | `brain.rs` | The `MoveFromConeOfFire` class |
| Player eye height 88 (fixed, T-14: 85, the `sv_defaultviewheight` default) | engine | Player class (`viewheight`) |

## Port or script?

No new scripting language is needed. EF2 already has two: level scripts (`.scr`) and state
machines (`.st`/`.ai`). Nearly every gap above is a missing engine primitive that those scripts
call: a flag, a condition, a behaviour or an event. Recommended split:

- **Engine (general, also for other Übertools games).** Named actor flags and state flags; the
  conditions that read them; the strategos cone-of-fire check; behaviour argument handling; the
  missing events in section 6. These are Ritual's shared actor framework, so porting their logic is
  the "engine, not game" route.
- **Per-game rules module (EF2 only).** Adaptive armour; gameplay constants that the DLL hard-codes
  and the data doesn't carry (the 128-unit cone distance, the ±5° cone, the 300 adaptation limit);
  and anything later found to be EF2-only. Keep it as a Rust module per game, with its constants
  named and each pointing back to the DLL address that supports it. A data file would also work,
  but would only move numbers out of Rust.

## Suggested order of work

1. Named actor flags (finding 1). The largest effect for the least code, unlocking `OTHER_DIED`,
   `IN_ALCOVE`, `TURRET_MODE`, `DISABLED`, `CRIPPLED` and `cannotuse`.
2. `OTHER_DIED` broadcast and the cone-of-fire check (findings 2 and 3).
3. `flags +notarget` and `getnextentity`.
4. Adaptive armour as an EF2 rules module (finding 5), after reading the adapted-hit path.
5. Behaviour arguments (`watchEntity`'s clips, then the no-op behaviours), one class at a time.
