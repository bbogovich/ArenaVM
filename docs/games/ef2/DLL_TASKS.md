# Elite Force II: DLL-backed task queue for characters and scripts

November 2026. A queue of concrete changes to ArenaVM's character AI and scripted events. Each one
was checked against the original game logic (`gamex86.dll`). This page follows on from
[DLL_GAP_ANALYSIS.md](DLL_GAP_ANALYSIS.md), which has the method, the recovered tables, and the
first findings (named actor flags, `OTHER_DIED`, cone of fire, adaptive armour persistence).
Rows T-31 to T-38 were added later in November 2026 from `--arena-script-check` (commands accepted
but not carried out) and from watching the drives' cutscenes.

## Method

- **Static reading only.** The DLL was disassembled (`llvm-objdump`) and decompiled (Hopper),
  never run. No code was copied. Ritual's source in the discs' `code/` folders was not read.
- **Behaviours.** Each behaviour is a class registered with the class system. Its response table
  maps the `args` event to its argument parser. Its virtual table (found through its constructor)
  gives Begin (slot 4), Evaluate (slot 5) and End (slot 6). Strings stored after each virtual
  table name the class's internal states (`TORSO_AIM_AND_FIRE_AIM` …).
- **Return codes (Read).** An Evaluate returns 0 for success, 1 while still running, and 2–10 for
  failure. The actor keeps the code at `+0x4d8`. `BEHAVIOR_SUCCESS` (`0x10100f00`) is code 0;
  `BEHAVIOR_FAILED` (`0x100f083c`) is codes 2–10.
- **Data counts** are lines in the NPC state machines (`.st`/`.ai`, without the player's), unless
  marked as scripts (`.scr`) or TIKIs.
- **Confidence.** *Read*: followed in the disassembly, including branch directions. *Derived*:
  inferred from code shape, names, strings or offsets. *Open*: not settled.

Already being implemented elsewhere, so left out of this queue except as dependencies: named actor
flags (`setactorflag`, `notifyothersatdeath`, `setturretmode`, `disable`, `cripple`, `in_alcove`)
and the conditions `OTHER_DIED`, `IN_ALCOVE`, `TURRET_MODE`, `DISABLED`, `CRIPPLED`,
`IN_CONE_OF_FIRE` and `IN_PLAYER_CONE_OF_FIRE`.

## Task queue

Ordered by player-visible effect for the work involved. "Engine" means Ritual's shared actor
framework (also needed for other Übertools games). "EF2 rules" means EF2-only game design that
belongs in a per-game rules module.

| ID | Task | Why (effect, data use) | DLL evidence (confidence) | Size | Engine / EF2 rules |
|---|---|---|---|---|---|
| T-01 | **Done (November 2026): arguments read, pre-fire before aim, aim ends on a clear shot; the shot test is `sees` until T-03 gives sight its field of view.** **`torsoAimAndFireWeapon` arguments and order.** In `brain.rs` `run_behaviors`/`volley`, read the four on/off arguments: 1 fire without a clear shot, 2 aim only, 3 repeat for ever, 4 fail when no clear shot. Run pre-fire before aim, and end aim only on a clear shot (a `CAN_SHOOT_ENEMY`-style test). Without arg 4, keep aiming instead of failing when the enemy is hidden | Every ranged character's shooting. Retreating mercenaries should aim, not fire (`(0,1)`, 36 uses). Teammates repeat (`(0,0,0,1)`, 14). 280 uses in 45 files | Class `0x100550d4`, `SetArgs` `0x10054d14`, Evaluate `0x10054ee4`, aim check `0x10054408` (Read; shot test Derived) | M | Engine |
| T-02 | **Done (November 2026): `Context::side_clear`, a body sweep that far from the facing (assumed) plus floor at the end.** **`LEFT_CLEAR`, `RIGHT_CLEAR`, `REAR_CLEAR`.** In `brain.rs` `condition`: box-trace with the actor's own size and clip mask from its origin, for the distance given in arg 1 (required), to its right, left or rear. True only if fully clear and a walk check there passes | Dodging and sidestepping characters choose the side that is actually open, instead of walking into walls (always true today). 97 + 95 + 1 uses; data distances 64, 80, 96 | `0x100f51c4`, `0x100f54b4`, `0x100f4e84`; walk check `0x1011422c` (Read; facing vs move direction Open) | S | Engine |
| T-03 | **Done (November 2026): `sees` (enemy pick, `CAN_SEE_ENEMY`, `CAN_SEE_PLAYER`) checks range 1536 or `visiondistance` (and the far plane), the character's `fov` (±75° by default; from the data since December 2026) flat from the body's facing, then a line to the target's middle or else its top, cached 0.2–0.3 s; the shot tests keep the line only. Facing is the body's, not the eye tag's (assumed close enough).** **Sight: field of view, distance and caching.** `sees` for `CAN_SEE_ENEMY`/`CAN_SEE_PLAYER` and target selection: 150° FOV (±75°), vision 1536 (not 1500) capped by the far plane, trace (mask `0x40019`) from the eye to the target's centre then its top, and a cached result recomputed every 0.2–0.3 s | Characters no longer see and react to a player behind them, so sneaking up works as in the original. 67 + 3 condition uses, plus every enemy pick | Constructor `0x10119edc` (Read) | M | Engine |
| T-04 | **Done (November 2026): no wait works for ever, `waitforanim` ends with the clip (played once), `wait` ends after its time; the node's entry thread runs on arrival and its exit thread when the work is done. Animation lists not done: no map node uses them.** **`Work` with no node wait never finishes.** Drop `WORK_TIME` in `brain.rs` `work_at_node`. With no wait, loop the node clip and leave the behaviour running. Add the node's `waitforanim` (done when the clip ends) and animation lists | Workers at consoles (m1l1a drones and 42 other machines) stop working after 4 s and take their `BEHAVIOR_SUCCESS` exits. 43 uses | Work Evaluate `0x1005affc`; the at-node choice `0x1005b0c4`–`0x1005b160` goes to a state that does nothing for ever (Read; node field names Derived) | S | Engine |
| T-05 | **Done (December 2026): modes, repeat, five tries, `BackAwayFromEnemy` on mode 2 (its "behind" taken from the enemy, assumed), and arg 6: it faces its enemy as it goes (`0x10114891`), and the clip is the hold's `CombatWalk` within 25° of where it faces, a strafe to 135°, `CombatBackpedal` beyond (`0x1003b0c0`).** **`MoveRandomDirection` modes and repeat.** In `start_behavior`/`random_point`: arg 4 mode (0 any, 1 ±45° ahead, 2 ±45° behind), arg 5 repeat (never completes), arg 6 combat clips by direction. Trace the full distance, accept a clear length ≥ arg 3, 5 tries, arrival radius 16. Base `BackAwayFromEnemy` on mode 2 | Wandering and retreating look and time out as in the original. 27 repeat uses finish early today and take exits the original never takes. 89 + 45 uses | `0x1003c168` (arguments), `0x1003aa18`–`0x1003aeb4` (choice), Evaluate `0x1003c568` (Read); BackAway `0x10175de0` (Read); combat clips Derived | S | Engine |
| T-06 | **Done (December 2026, `adapt.rs`), except the shield, which is a flat patch; the `enemyadapted` remark came with T-36.** **Adaptive armour (EF2 rules module).** Per hit from the player: track damage per means of death in a level-global table (3 entries at most). At 300, mark adapted and broadcast `enemyadapted`. Adapted hits do **zero** damage and show the shield effect. Persist through game variables; `loadadaptiondata`, `cleararmoradaptions`. Engine side: an armour hook that sees each hit and can change its damage | The Borg (and the m1l3 boss) take every hit today. With adaptation, phaser and rifle stop working and the player must switch weapons, as designed. `borg_aidata.tik` (all Borg) | `0x1012457c`, `0x10124eb8`, `0x10124ac0`, `0x10124888` (Read); never adapt: `suicide`, `imod_primary`, `imod_secondary` (Read) | M | EF2 rules + Engine hook |
| T-07 | **Done (November 2026): `World::player_velocity` per tick; the touch is the player moving while within 34 units (assumed, as pushing aside).** **`IN_THE_WAY` rule.** Replace `in_the_way` with the strategos test. The player is within 200 units, and that is at most 0.75 × the player's speed; the player is moving towards the actor with a bullet or projectile weapon out; and the actor is within ±30° of the player's view. A player's touch (`dotouch`) also counts. Keep it as state flag `0x20000`, OR'd with touched (`0x800`) | Teammates step aside only when the player walks at them armed, not whenever the player stands nearby (60 uses) | Strategos `0x102d9120` (Read) | S | Engine |
| T-08 | **Done (November 2026).** **`flags +notarget` / `-notarget`.** Handled in `Actor::flag_command` for scripts, state machines and definitions; `look_round` skips `notarget`; `god` sets `immortal`. Other entity flags (`blood`, `explode`, `die_gibs`) are stored but not read yet. Implement `flags` (script and state machine) as entity flag bits. Make enemy selection (`look_round`, `is_enemy_of_mine`) skip `notarget`; `god` means no damage | Hidden or dormant Borg drones and the m5l2c turrets are still targeted and shot at by teammates. 62 calls | Entity `0x101d537c`, bit `0x10` at `+0x1d8` (Read; targeting skip Derived) | S | Engine |
| T-09 | **Done (November 2026): `Context::within` (strict, band then flat, flag 4 flat; a band of 0 is none, assumed); `ENEMY_WITHIN_RANGE ( min , max )` inclusive; `CHANCE ( p , 1 )` once a state. Re-picking enemies when `RANGE` has none is not done.** **Range and chance arguments.** `RANGE`: strict `<`, centre to centre, optional height band (args 2–3, the minimum defaults to −max) and flat (arg 4); with no enemy, re-pick enemies and return false. `PLAYER_RANGE`: same. `ENEMY_WITHIN_RANGE ( min , max )` is min ≤ d ≤ max (today 32 is taken as the maximum). `CHANCE ( p , 1 )` rolls once per state | Dodge states roll once rather than ten times a second (22 uses); cowering uses its real band (4); height-banded ranges (11+) | Distance test `0x100c4cb4` (Read); `CHANCE` (Read); `PLAYER_RANGE` (Derived) | S | Engine |
| T-10 | **Done (November 2026). The speed's unit isn't known: a speed s turns at s/60 of ArenaVM's 360°/s (60 is the DLL's default, `0x10117726`; assumed).** **`RotateToEntity`: arg 1 is a turn speed.** Set the turn speed from arg 1 for the behaviour's run and restore it after. Succeed when facing within ±1.5°. Fail with no target. Honour arg 3 (`"player"`) | Commanders, bashers and the Borg boss stand turning for 10–15 s instead of a moment. 11 uses | Evaluate `0x100426b0` (±1.5°), turn speed `0x101179d8` on actor `+0xc24` (Read) | S | Engine |
| T-11 | **Done (December 2026), unit tested, not yet watched in play: `warn`, `bears_on` and `swing_reaches` in `arsenal.rs`. `+0x358` is between `meleeattackstart` and `meleeattackend`, which only Munro's bat'leth states use, so `INCOMING_MELEE_ATTACK` is about the player's swings; `INCOMING_PROJECTILE`'s optional argument is the seconds left before it hits (Read). `ENEMY_PROJECTILE_CLOSE` holds until the machine changes state (assumed, as the other state flags).** **Projectile and melee warnings.** `INCOMING_PROJECTILE`: on launch the shooter traces 1000 units and tells the actor hit (`incoming_proj`); after 0.1 s the condition is true while a 1000-unit trace along the projectile hits the actor. `ENEMY_PROJECTILE_CLOSE`: projectiles with `notifyactors 1` tell actors within 192 units each think; it is set when the owner is hostile. `INCOMING_MELEE_ATTACK`: a Sentient enemy with `+0x358` set whose 160-unit view trace hits the actor | Characters dodge rockets, grenades and melee swings. 20 + 16 + 23 uses; `notifyactors` in 21 projectile TIKIs | Handlers and `0x10352cac` (Read); the meaning of `+0x358` is Open | M | Engine |
| T-12 | **Done (December 2026). Watched: in m9l1a the knife and bat'leth fighters close in and swing; in m8l1a an Idryll's shield stops a hit from the front and not from behind. The Klingon boss's stages play (m9l2). The damage threshold restarts when its time is up or it is passed. `CURRENT_ENEMY_HAS_NUMATTACKERS_LESS_THAN` counts the group's `attackingenemy` flags on the same enemy and `GROUP_HAS_THIS_NAME_LESS_THAN` the group's characters of one `name` (Derived); both are true with no group (Read). `HAVE_ARMOR` came with `armor "ShieldArmor"` (`Guard` in `actors/mod.rs`, from `0x10125c60`, Read): a pool that takes whole hits within `usearmordirection` until it runs out, the last hit going through, `noprotection` kinds passing, a stopped hit still harming by `setmyarmormultiplier` (0 unless set), and the weapon's `ReflectionModel-<means>` showing. The bearing is taken from the way the character faces (assumed). `ATTACKED` now holds for a hit that did no harm.** **Small table conditions.** `DAMAGE_THRESHOLD_EXCEEDED` (with `setdamagethreshold max duration` and `cleardamagethreshold`: damage summed over a window, state flag `0x2000`); `HEALTH_PERCENT_IN_RANGE` (lo ≤ % ≤ hi, both ends included); `WEAPON_IS_MELEE` (primary fire type 3); `HAVE_ARMOR` (armour amount > 0); `CURRENT_NODE_COVERTYPE` (0 none, 1 crate, 2 wall; reads the maps' `setcovertype`); `CHECK_ENEMY_YAW_RANGE ( a , b )` (the enemy's bearing from the actor's yaw within [a, b]); `ANY_ENEMIES_NEARBY` (a hostile actor within range, strict, 3D); `CURRENT_ENEMY_HAS_NUMATTACKERS_LESS_THAN` and `GROUP_HAS_THIS_NAME_LESS_THAN` (group counts) | Boss stage changes on damage bursts and health bands; melee/ranged switching; cover-type choices. 10 + 12 + 11 + 3 + 10 + 3 + 5 + 8 + 4 uses | `0x102ffa10` and the conditional table handlers (Read; yaw range Derived) | M | Engine |
| T-13 | **Done (November 2026): `OTHER_DIED` and `NO_PATH` (set when `go` finds no route) clear on a state change.** **`NO_PATH` and when state flags clear.** Set state flag `0x400` when a move finds no route (`nav.route` fails). Clear all state flags (`OTHER_DIED`, `NO_PATH`, damage threshold, touched…) when the actor's state changes | `NO_PATH` exits (13 uses) work. `OTHER_DIED` (built elsewhere) clears at the right moment | Setters `0x1016854a`, `0x10169940`; reset `0x100e9004`, called from `0x100c7784` and `0x100c68a4` (Read) | S | Engine |
| T-14 | **Done (November 2026).** **Player eye height 85.** Change the EF2 profile's `eye` in `engine/src/games/mod.rs` from 88 to 85 | Line of sight to the player (`CAN_SEE_PLAYER`, aiming at the head, cone checks) is 3 units off. Everywhere | `sv_defaultviewheight` default `"85"` (`0x10539a14`), applied at `0x102866bd`/`0x1028ca27` (Derived) | S | EF2 rules (profile) |
| T-15 | **Done (November 2026); out of range is now d ≥ range.** **Follow ranges while fighting.** Add `followcombatrange`/`followcombatrangemin` (defaults 512/256). Make `FOLLOW_TARGET_OUT_OF_RANGE` and `WITHIN_FOLLOW_TARGET_MIN_RANGE` use them while the actor has an enemy | Teammates (Chell, Telsia…) keep the script's combat spacing instead of crowding the player in fights. 25 calls | Actor `+0xaf4`/`+0xaf8`, conditions `0x100f9ab0`/`0x100fa150` (Read) | S | Engine |
| T-16 | **Done (November 2026), from scripts and state machines.** **`setactivationdelay` / `startactivationtimer` / `ACTIVATION_DELAY_DONE`.** Store the delay (`+0xa70`) and the start time (`+0xa74`) per actor; the condition is now ≥ start + delay (both default 0) | Ambushers wait their scripted delay before acting. 12 + 12 uses | Actor `+0xa70` (Read) | S | Engine |
| T-17 | **Done (December 2026). There was no child to send it to: `attachactor` (`0x100c5198`), which hangs the two arms from the rig's bones, wasn't handled either, so the boss had no arms. Both are now, and the arms' shots come from the clip event `proj` (`0x100c06f0`). No data uses `childsuicide`; not done.** **`childusebehaviorpackage` takes a child name.** In `brain.rs` `command`: arg 1 is the child (attached part) name and arg 2 the package. Send the package to that child's brain | The Klingon boss's crane arms never change behaviour. 16 uses | Event documentation, data `childusebehaviorpackage left_arm rigarms_repair` (Derived) | S | Engine |
| T-18 | **Done (December 2026): 49 patrol nodes in four levels stop a patroller; seen in m2l1. The random-wait flag (node `+0x114`) is not read: no map uses it.** **Patrol details.** Search 512 (not 1024) for the first node. At a node with an animation, stop, play it and wait before going on | Patrolling guards pause at their look-around nodes as in the original. 51 uses | `0x1003cb9e` (512, Read); at-node `0x1003d214`–`0x1003d4f6` (Derived) | S | Engine |
| T-19 | **Done (November 2026), with T-10's speed scale; `WatchEntity` keeps arg 1 as its time.** **`Watch` / `WatchEntity` turn speed.** Treat `Watch`'s arg 1 and `WatchEntity`'s arg 2 as turn speeds (default 360). Make `Watch` face its enemy while running | Borg boss and drones track the player at the scripted speed. 3 + 370 uses | `Watch` `0x1012dea4`, default `0x1012dca4` (Read); `WatchEntity` arg 2 (Derived) | S | Engine |
| T-20 | **Done (November 2026): `wait` on a trigger sets the time between triggerings, on a door its stay-open time (events `DoorWait`, `DoorNoise`; kept in saves as `door_settings`); a door's `noise` plays when it is used, locked or not.** **Doors: `wait` and `noise` sent by scripts.** In `movers.rs`, let scripts set the stay-open time (−1 = stay open) and the use sound | Scripted doors close when they should stay open. 9 + 19 calls (m3l1b and others) | Trigger `0x10322a78` (`+0x250`), `0x10322468` (Derived) | S | Engine |
| T-21 | **Done (December 2026): `Ent::handles_damage`, kept in saves; `gethealth` answers for things that aren't characters. A script object is never removed at 0 health by the engine (assumed).** **`handlesdamage`.** Without it, a script object's damage only runs `ondamage` and takes no health. With it, health goes down. Don't remove script objects at 0 health unless the script does | The m6 exterior ship parts vanish instead of swapping model. 7 calls | Branch at `0x102e507c` (Read) | S | Engine |
| T-22 | **Done (November 2026).** **`getnextentity`.** A thread command that returns the next entity with the same name | Scripted loops over towers, snipers and door triggers in m10/m11 stop at the first. 16 calls | `0x1022e760` (Derived) | S | Engine |
| T-23 | **Done (November 2026): kept in the character's keys (`customthread:damaged`), so saves keep it.** **`addcustomthread "damaged"`.** Run the named thread when the actor is hurt; an empty name clears it | Scripted reactions to damage on bosses and set pieces. 9 calls | Damage handler `0x100eb5c8` (Derived) | S | Engine |
| T-24 | **Done (December 2026).** Ducking characters' `roll_left`/`roll_right` waits for a ducking posture. **`Strafe` and `CircleStrafeEntity`.** `Strafe ( n )`: 0 and 1 pick a side, 2 random with fallback; a 64-unit side trace (the `LEFT_CLEAR`/`RIGHT_CLEAR` trace) or fail; succeed when the clip ends. `CircleStrafeEntity`: steer round the target, fail when blocked, otherwise keep running | Lurkers, the commander, crabs and leviathans dodge sideways instead of standing still. 5 + 10 uses | `Strafe` `0x1017eed8`/`0x1016f0a4` (Read; side naming Derived); `CircleStrafe` `0x1016ff9c` (Derived) | M | Engine |
| T-25 | **Done (December 2026), with what kept the boss from fighting at all: stages start at 1 (`0x100b45e0`) and `gotostage`, `gotonextstage`, `gotoprevstage` work from level scripts; `globalstate` rules come first in a package unless its state has `ignoreglobalstate`, which the master machine never reads (`0x100c7c6f`, `0x100c97dc`); `havething`/`HAS_THING`; `immortal` stops health at 1 rather than stopping harm (`0x102f04d9`); and `PAIN`, `SMALL_PAIN`, `SHOW_PAIN` are three things (`0x100d5fb0`). The side of the player it lands on is assumed.** **Borg boss teleports.** `TeleportToPlayer`, `AnimatedTeleportToPlayer ( start , end )` (start clip, move to a clear spot about 75 units from the player found with a floor trace, end clip, face the player) and `GotoHelperNodeNearestEnemy` | The m1l3 Borg boss's stages 1, 3 and 4 never reposition. 6 + 1 + 3 uses | `0x10156940`, `0x10156570`, `0x100505e8`; `GotoHNNE` `0x10034e49` (Derived) | M | Engine |
| T-26 | **Done (December 2026): unit tested, not yet watched in mission 11. Holding the aim at arg 2 stays derived.** **`SnipeEnemy` arguments 2–5.** Freeze the aim point at arg 2 seconds; offset the aim point by a random 0–2× args 3–5 per axis | Mission 11 rebel snipers' warning shot misses on purpose, as designed. 2 uses | `0x10046391`, `0x1004674b` (arithmetic Read; arg 2's purpose Derived) | S | Engine |
| T-27 | **Done (December 2026): `ACTOR_FLAG` reads the named flags, and `setactorflag immortal`/`pushable` reach their fields. `touchtriggers` lets a script object set off the triggers that answer to such things; with it, every trigger's `spawnflags` are read as `0x1031422c` reads them (`Ent::answers_to`), and `trigger_hurt` harms. `allowfall` needs nothing: ArenaVM's characters never stop at ledges. `touchtriggers 0` on a character isn't done.** **`allowfall`, `touchtriggers`, `immortal` as named-flag aliases, and `ACTOR_FLAG`** (after the named-flag work; `ACTOR_FLAG` looks the name up in the flag table, 11 uses) | Small; mostly bookkeeping until the flags' readers exist. 11 + 7 + 6 | Flags `0x21`, `0x30`, `0x28` (Read) | S | Engine (depends on named flags) |
| T-28 | **`weather` done (December 2026, `weather.rs`), with `wind_direction` and `wind_intensity`: read from cgamex86.dll `0x3004b89c` (each frame), `0x3004a720` (a drop) and `0x3004b4a0` (splashes); looks from `global/emitters.scr`. Assumed: a change of wind is instant, and weather that is switched to another kind starts afresh. `wind_gust` isn't done (no script uses it). The rest is done too (December 2026): `attachmodel`, `removeattachedmodel` and `attachanim` (`Attached` in `actors/mod.rs`), `attach` (hangs from the bone and stops being solid, `0x101d66c0`, `0x101d38a4`), `playerviewangles`, `ghost` (not solid, `0x101f1650`) and `setbloodmodel` with `bloodmodel` (`World::bleed`, `0x102f29a4`, `0x102f2134`). Not done: `attachmodel`'s times and `detach_at_death`, `attach`'s offsets, blood splashes on walls.** **`weather`, `attachanim`, `attach`, `playerviewangles`, `setbloodmodel`, `ghost`** | Rain and snow in 12 levels; Idryll elites' shields; the m7l1b crate creature; scripted camera turns. 13, 10, 8, 9, 6, 5 calls | Event table; `weather` on `$world` (Derived) | M | Engine (rendering for `weather`) |
| T-29 | **Done (December 2026, `hold_still` and `hold_position` in `brain.rs`): the weapon's `CombatGunIdle`/`IdleGunIdle` on the arms for a random 0 to 2.5 s, then one fidget (`CombatGunTwitch`/`IdleGunTwitch`, or `twitch` with no weapon), and none for 2.5 s after it. Only the compression rifles' holds name a fidget that is a clip. Assumed: the legs return to `idle` after a fidget, and the pose carries over when a machine holds again at once.** **`HoldPosition` idle and twitch clips.** Play the gun-idle clip and, at random intervals, a twitch from the gameplay database objects | Characters holding position fidget as in the original. 107 uses. Cosmetic only | `0x1003a718`, `0x10039a48` (termination Read; clips Derived) | S | Engine |
| T-30 | **Done (December 2026, `noise.rs` and `brain.rs`): shots, pain, deaths and projectile hits are heard up to 1,500 units off through open doors (map areas); `NOISE_HEARD`, `Investigate`, `UseAlarm` and `Hibernate` run.** With it, `CHECK_VAR` compares words (mission 10's guards no longer skip to combat), and scripts' `attack` and `setvar` work on characters | Mission 10 guards raise the alarm and search; Borg drones go back to alcoves. 3 + 2 + 1 uses. The alarm was watched in m10l2a: a wounded guard runs to the panel, pulls it, and reinforcements come 2–3 s later. Not watched: hibernating | See finding B7 | M | Engine |
| T-31 | **Done (November 2026): `make_player_stand_in` in `acting/spawning.rs` makes `fakeplayer` (the player's model, else `char/munro.tik`, assumed) where the player stands, AI off; `removefakeplayer` removes it; `model` on a character changes its body. The real player isn't hidden: ArenaVM doesn't draw the player's body. Checked in m1l1a's lift scene: the stand-in rides the lift and the camera follows it.** **`fakeplayer` / `removefakeplayer`.** Make a character named `fakeplayer` that looks like the player (the scripts then set its model), standing where the player stands and facing the same way. Hide the real player until `removefakeplayer`. It takes the usual character commands (`playdialog`, `warpto`, `anim`, `walkto`, `turntoangle`, `headwatch`, `useactorweapon`) and rides lifts like any character | Cutscenes in 7 levels (m1l1a, m1l1b, m1l3, m3l1b, m8l2a, m10l1, m10l2a) show Munro speaking and moving through this stand-in (20 `playdialog`, 14 `warpto`, 9 `anim`). Today `fakeplayer` is on the `LATER` list, so `$fakeplayer` doesn't exist: its lines aren't spoken and cameras that `watch` it don't follow (m1l1a's lift scene) | Events `0x104c3ae0`/`0x104c3b40` and their documentation ("create a fake version of the player, hide the real one…") (Derived); script counts (Read) | M | Engine |
| T-32 | **Done (November 2026): `Ent::required_means`, checked first in `hurt_at` (before `ondamage`, assumed); kept in saves. Only m5l2a, m5l2b and m7l2b use weld panels.** **`addrequireddamagemod`.** Keep a list of means of death per entity. When the list isn't empty, damage of any other means does nothing (no health lost, no `ondamage`) | The welding panels (`global_weld.scr`, 462 calls in loops) give way only to the phaser and the vaporizer, as designed; other weapons do nothing | Event `0x103e6420`, "Adds the required MOD for damage to be applied" (Derived; the check's place in the damage path not read yet) | S | Engine |
| T-33 | **Done (December 2026): a straight shot from the entity to the target; with an angle, a lob that lands on it, solved by `0x10211790`, that goes off after `life` seconds or else when it's due (handler `0x101ddfcc`, Read; an earlier reading here missed the last two arguments). Every script call with an angle uses a projectile that falls, every one without uses one that doesn't. A character is aimed at 48 above its feet, a thing at its origin (assumed).** **`projectileattackentity ( tiki , target [, angle , life] )`.** Launch the named projectile from the entity at the target | Scripted turrets and set pieces fire at their targets (288 calls, 8 files; the m4 turrets) | Event `0x104d8080`, format `ssFF` (Derived) | S | Engine |
| T-34 | **Done (November 2026): on `script_*` entities they clear `ondamage`/`ontouch`; on others `nodamage` stops harm until `takedamage` (triggers included, as the DLL's Entity handler; `Ent::no_damage`, saved); characters keep `immortal`.** **`nodamage` and `notouch`.** On an entity: it takes no damage. On a trigger: remove its `ondamage` / `ontouch` thread | Destroyed set pieces stop reacting to further shots and touches (208 + 208 calls, 25 and 8 files) | Entity `0x104d5d40`, trigger `0x103e5ca0`, `0x103e59a0` (Derived) | S | Engine |
| T-35 | **Done (December 2026): `groupnumber` sets the same group as `setgroupid` (one handler, `0x10102ca8`), below 0 for none (assumed); a group order reaches the sender too (assumed). From state machines the others take `actortype` and the named flags; `aggressive` is still counted as not implemented. `checkforspace` makes `spawnnow` give nothing while a living body stands in the spot (32 by 32 by 96, assumed).** **`sendeventtogroup` and `checkforspace`.** Send a command to every member of an actor group; a spawner checks for room before spawning | Group orders in 5 files (85 calls); spawners don't stack characters inside each other (93 calls, 9 files) | `0x104e5460`, `0x103e2440` (Derived) | S | Engine |
| T-36 | **Done (December 2026, `talk.rs`), with what it needs: `dialog` and `alias` on characters, greetings, and the state machines' `incontext` remarks. `setdialogmode` changes nothing in play, as scripts only ever say `normal`; `anxious` (speaks up on its own), `radiusdialog` and `contextresponse` aren't done, as nothing uses them. The second argument of `settalkwatchmode` (the `talk` and `conv-idle` clips) isn't done: only a bar dancer has those clips.** **`settalkwatchmode` and `setdialogmode`.** How a character turns to a speaker (`turnto`, `headwatchonly`, `ignore`) and whether it talks when used (`anxious`, `normal`, `ignore`) | Teammates and crew turn their heads or bodies to speakers, and refuse or answer Use, as scripted (110 + 107 calls, 17 files) | `0x104e5820`, `0x104e3a80` (Derived) | S | Engine |
| T-37 | **Done (December 2026): light groups are baked into the map by name, not dynamic, on lightmaps and by vertex. Moving lights done too: `lighton`/`lightradius` (secret1 only; m9l2's calls are commented out), `dlight` and `tagdlight`.** **`light_lightstyle` and `lighton`/`lightradius`.** Dynamic light groups with light styles | Flickering and switched lights in many levels (1398 calls). Needs the dynamic lights the renderer doesn't have yet | `0x103d81c0` (Derived) | L | Engine (rendering) |
| T-38 | **Done (November 2026): the cause is `$klingon.ai_off);` in each thread; the compiler now leaves out a statement it can't read, to its `;`, and keeps the function.** **m7l1b's four sewer-sighting threads don't compile** (`unexpected Sym(")")` at lines 6139, 6167, 6213, 6241 of the level script). Find the construct the parser rejects and accept it. KNOWN_ISSUES calls it a typo, but if the original game runs those threads its parser takes the construct (assumed) | The team reunion and the gate after the basher pit (listed as blocking the campaign) | `--arena-script-check` (Read) | S | Engine (script compiler) |
| T-39 | **Part done (December 2026): health bars, `addhud`/`removehud`, `setstat`, `addhealth`, `maxhealth`, `iswithindistanceof`, `killalldialog`, `time_scale`, `endpath`, `animateonce`, `setframe`, `sound_locked`, `doradiusdamage`, `allowattackfromotherscriptobjects`, `orbit`, `setbehaviorpackage`, `sethatemodifier`, `locatecamera`, `forcemovetype` (the player's body in view; `openportal` and `closeportal` only save drawing and are left out), gravity paths' `activate`, `deactivate`, `speed`, `radius` and `maxspeed`, `jumpto` (no level reaches it: m5l2b's tripwire tracks are all loops). Accepted with nothing to do: `farplane_fog` (fog is on already), `strictlyfollowpath` (nothing reads its flag, `0x55`), `allowfall` (see below). `addrosterteammate1-4` and `removerosterteammate1-4` do nothing in the game either (their handler, `0x100166c8`, is empty).** **Script commands no code names** (found December 2026 by comparing every call in the level scripts with the source; calls in brackets): `updatebosshealth` (21) and `maxbosshealth` (16), `time_scale` (9), `setstat` (9), `endpath` (14), `allowfall` (11), `killalldialog` (8), `strictlyfollowpath` (8), `sethatemodifier` (7), `iswithindistanceof` (7), `addrosterteammate1-3` (9), `animateonce`, `setframe`, `setbehaviorpackage`, `locatecamera`, `farplane_fog` (4 each), `forcemovetype`, `addhealth`, `sound_locked` (3 each), `orbit`, beams' `activate`/`deactivate` (2 each), and singles. | Boss health bars, slow motion, the team display, m4l1a's side-scrolling secret, m6's draining beams. `iswithindistanceof` answers a script's question, so ignoring it can stall one | Names and argument lists in `events_v2.json`; handlers not read yet | L, in parts | Each is generic. `addhud`/`removehud` (56) and `openportal`/`closeportal` (51) need a look first: the interface and visibility may already cover them |
| T-40 | **Done (December 2026).** The tricorder's puzzles (wave matching, power routing, keypads; about 30 in 20 levels, listed in ITEMS.md): the game's own scripts run them on its own screens. Needs screens put up by `addhud` that take the mouse, `sendclientcommand` with `globalwidgetcommand` (`title`, `shader`, `shadercolor`, `enable`, `disable`, `hide`...), `ServerThreadToRun`, `script thread` hover commands and time limits | Missing play: holding Use solves them all | Scripts and `ui/tri_*.urc`; nothing needed from the DLL but `sendclientcommand` and `getnumfreereliableservercommands` | L | A setting to keep solving them by holding Use, for controllers and the test routes |

## Findings

### Behaviours

#### B1. `torsoAimAndFireWeapon` (280 uses, 45 files)

Class at `0x100550d4`, `SetArgs` `0x10054d14`, Begin `0x10054ea4`, Evaluate `0x10054ee4`, state
setter `0x10051f10`. *Read*, except where marked.

- **Arguments.** All four are integers stored as on/off flags:
  - Arg 1 (`+0x68`): fire even when there is no clear shot.
  - Arg 2 (`+0x7c`): aim only. The volley never reaches its firing phase.
  - Arg 3 (`+0x7d`): repeat. On success or failure the behaviour restarts itself and reports
    "running".
  - Arg 4 (`+0x1d1`): fail if there is no clear shot once aiming is over.
- **Data.** `(0)` 216 uses, `(0, 1)` 36 (always while backing away: aim, don't shoot), `(0, 0, 0,
  1)` 14 (`p_team_combat.st`, the player's teammates), `(1)` 11.
- **Order of phases.**
  1. Pre-fire clip, if the weapon's hold has one and arg 2 is off.
  2. Aim. The aim clip loops, and the time is between `AimTimeMin` and `AimTimeMax` (`+0x58`,
     `+0x5c`; both ≤ 0 means wait for the aim clip to end).
  3. Attack, until the actor's shot counter (`+0x3a4`) reaches `ShotCount`.
  4. Post-fire clip if there is one, then success.

  ArenaVM's order is aim, then pre-fire, then fire, then post-fire. In the DLL the pre-fire clip
  (raising the weapon) comes first.
- **Aiming ends only with a clear shot.** The aim phase (`0x10054408`) does not end on the timer
  alone. The actor must also pass the enemy manager's shot test (`0x1010b394` → `0x1010b030`, the
  test the `CAN_SHOOT_ENEMY` handler `0x100ef078` uses, *Derived*), or have arg 1. Otherwise it
  keeps aiming, or fails with arg 4.
- **What ArenaVM gets wrong.**
  - All four arguments are ignored.
  - Retreating mercenaries fire when they should only aim.
  - Nobody repeats.
  - Aiming finishes without a clear shot.
  - ArenaVM fails the behaviour as soon as the enemy can't be seen. The DLL keeps aiming unless arg
    4 is set.

#### B2. `Work` (43 uses): no node wait means work until told otherwise

Class at `0x1005b48c`, Evaluate `0x1005affc`, state setter `0x10059a38`, state names after the
virtual table at `0x104faa80`.

- **At the node** (*Read*, `0x1005b0c4`–`0x1005b160`):
  - If the node has an animation list, it plays the list (three list modes).
  - Otherwise, if the node's int at `+0x118` is set, it waits for the clip to end (state 4, then
    done).
  - Otherwise, if the node's float wait at `+0x124` is above 0, it waits that long (state 3, then
    done).
  - **Otherwise it goes to state 6. That state's Evaluate does nothing and reports "running"
    forever.** The worker keeps animating until a transition in its state machine takes it away.
- **Node fields.** Matching `+0x118` to `waitforanim` and `+0x124` to `wait` is *Derived*. The
  accessors are at `0x10248f38` and `0x10248fa8`, and the HelperNode events `wait` (float) and
  `waitforanim` exist.
- **ArenaVM.** Done (T-04): `NodeWork` in `brain.rs` follows this choice. Entry and exit threads
  (`setnodeentrythread`, `setnodeexitthread`) run on arrival and when the work ends; the exit
  thread is started by `0x102442fc` from the finish state, and the entry thread's place in the
  arrival state `0x1005a83c` (a call through the node, `+0xd0`) is assumed. Animation lists are
  not read: no shipped map's node uses them.

#### B3. `RotateToEntity` (11 uses): the number is a turn speed, not a time

Class at `0x100429f4`, `SetArgs` `0x10042010`, Begin `0x10042330`, Evaluate `0x100426b0`, End
`0x10042a44`. *Read.*

- **Arguments.**
  - Arg 1, a float (`+0x58`), is written as the actor's turn speed. The movement component is at
    actor `+0xc24`, field `+0x48`; the setter is `0x101179d8`. The old speed is saved and restored
    at End.
  - Arg 2 is the clip to play.
  - Arg 3 names the target: `"enemy"` (the default) or `"player"`.
- **Success** when the yaw difference to the target is strictly inside **±1.5°**. Until then it
  reports "running". With no target it fails ("Has no Entity to Rotate To").
- **ArenaVM.** It treats arg 1 as seconds, so `RotateToEntity ( 15 , "idle" )` turns for 15 s and
  then succeeds. Arg 3 (`"player"`, used by two lead-the-player machines) is ignored.

#### B4. `MoveRandomDirection` (89 uses) and `BackAwayFromEnemy` (45 uses)

`MoveRandomDirection`: class at `0x1003c7f4`, `SetArgs` `0x1003c168`, Begin `0x1003c4d8`, Evaluate
`0x1003c568`, direction choice `0x1003aa18`–`0x1003aeb4`. *Read* unless marked.

- **Arguments.**
  1. Clip.
  2. Distance (`+0x208`, default **1024**).
  3. Minimum clear distance (`+0x20c`, default **64**).
  4. Mode (`+0x204`): 0 = any direction (0–360°); 1 = within ±45° of the actor's facing; 2 =
     within ±45° of directly behind it (135–225°).
  5. Repeat (`+0x215`). On arrival, on failure, or when no direction is found, it restarts and
     keeps reporting "running", so it never completes.
  6. Combat movement (`+0x216`). It sets a flag on the movement component (`0x10117978`) and picks
     the clip from `CombatWalk`/`CombatRStrafe`/`CombatLStrafe`/`CombatBackpedal` by direction
     relative to the enemy (*Derived* from strings and branch shape).
- **Direction choice.** Up to **5 tries**. Each trace goes out to the full distance, and a
  direction is accepted when the clear length is at least the minimum. The steering's arrival
  radius is **16**.
- **Results.** Without repeat: success on arrival, failure when no direction is found or the
  steering fails.
- **`BackAwayFromEnemy`** (class at `0x1017e6f2`) contains a `MoveRandomDirection` set to mode 2.
  - Arg 2 becomes the distance and arg 3 the minimum (`0x10175de0`–`0x10175e1f`). Arg 4 (the lurker's
    `1`) is not parsed.
  - "Behind" is relative to the actor's own facing, not to the line from the enemy (*Derived*:
    the actor's angles are at `+0x100`).
- **ArenaVM.**
  - The arguments are mapped correctly (distance, minimum). But it picks a random length between
    the two and needs the whole line clear, with 6 tries.
  - Mode, repeat and combat clips are ignored. So the 27 repeat uses (`256 , 96 , 0 , 1 , 1`, the
    infection boss's `walk_footprint`) finish after one move, and their state machines take
    `BEHAVIOR_SUCCESS` transitions that the original never takes.
  - `BackAwayFromEnemy` walks straight away from the enemy.

#### B5. `Patrol` (51 uses)

Class at `0x1003e34c`, Evaluate `0x1003e2ec` (a 9-way state table at `0x104f7570`).

- **Success** (state 8, *Read*, `0x1003d71f`): when the node reached has an empty `target`. That
  matches ArenaVM.
- **Finding the first node:** it searches within **512** (`0x1003cb9e`, *Read*). ArenaVM searches
  1024.
- **At a node** (`0x1003d214`–`0x1003d4f6`, *Derived*): if the node has an animation, the
  patroller stops, plays it, and waits (a time from the node plus a random part, with a 1 s
  constant) before going on. ArenaVM never stops.
- **Failure** (state 7): no node found, or "Unable to find the next Node in the patrol path".

#### B6. `HoldPosition` (107 uses), `Watch` (3) and `WatchEntity` (370)

- **`HoldPosition`** (class at `0x1003a7f8`, Evaluate `0x1003a718`, *Read*). It never succeeds or
  fails on its own: in its hold and twitch states it always reports "running". ArenaVM's does
  too (T-29).
  - It plays the combat or idle gun-idle clip, and at a random interval plays a
    twitch (`HOLD_POSITION_TWITCH` / `WEAPON_TWITCH`, from the gameplay database objects
    `CombatGunIdle`, `IdleGunIdle`, `CombatGunTwitch`, `IdleGunTwitch`; *Derived*).
- **`Watch ( 10 )`** (class at `0x1015d5cc`, *Read*). Arg 1 is a **turn speed** (`+0x68`, default
  **360**), not a time. It turns toward the current enemy and reports "running" for as long as it
  has one. With no target it succeeds.
  - ArenaVM: no-op. Never completes, which is right, but it never turns.
- **`WatchEntity`.** Its Begin (`0x10056c90`) also saves the movement component's turn speed, as
  `RotateToEntity` does, so its arg 2 (`15`) is probably a turn speed too (*Derived*).
  - With **arg 4** set it also succeeds once its clip has played (*Read*, `0x10057047`: `+0x90` is the
    argument, `+0xb8` the clip's end). Done December 2026: attacks and poses written `100 , 20 ,
    clip , 1` had gone round until something else ended their state.

#### B7. Strafes, leaps, teleports and the rest (1–11 uses each)

- **`Strafe ( n )`** (5 uses; class at `0x1017e605`, Begin `0x1017ef08`, Evaluate `0x1017eed8`,
  *Read*).
  - Arg 0 strafes to one side and arg 1 to the other. Each first needs a **64**-unit clear trace,
    using the same functions as `LEFT_CLEAR` (`0x100f51c4`) and `RIGHT_CLEAR` (`0x100f54b4`).
  - Arg 2 picks a side at random (50%), then tries the other if the first is blocked.
  - Fails at once if blocked. Succeeds when the strafe clip ends (an anim-done event sets `+0x79`).
  - 0 is left and 1 right (*Read*, `0x1016f154`: the clips are `strafe_left` and `strafe_right`, or
    `roll_left` and `roll_right` when ducking). The clip's own travel moves the body.
- **`CircleStrafeEntity ( "enemy" , clip , 64 , dir )`** (10 uses; class at `0x1017e632`).
  - Moves round the target with steering. Fails when steering reports blocked (strings list the
    blocked-by-enemy, -world, -door… cases). Otherwise keeps "running".
  - Arg 3 (`+0x74`) is a distance from the target, and arg 4 the side (*Read*, `0x10170408`). Within
    the distance it heads 90 degrees off the line to its target, further away 45 to 55. If a trace
    that way is blocked it tries 80 to 90, then 120 to 130. Side 0 turns these to its right.
  - It fails after three checks in a row within 1.5 units of one place (`0x10170368`).
  - Assumed: the trace's length (64), and that a side-stepping clip faces the target.
- **`LeapToEnemy ( angle )`** (3 uses; created at `0x10145f1c`, Begin `0x10145fc0`). *Read:* it steers by the
  DLL's `Jump`: a lob at where the enemy stands now, up at `angle` degrees (`0x10116188`, solved by `0x10211790`;
  no throw when that angle can't get there). `jump`, `fall` in the air and `land` play, and it ends once down
  (`0x103115d0`). **Done (December 2026).**
- **`GotoHelperNodeNearestEnemy ( "combat" , "walk" , 9090 )`** (3, Borg boss).
  - Finds the node of the given type nearest the enemy within arg 3 (`0x102472a8` / `0x10247c08`
    are called with `+0x90`), and walks there with the clip.
  - Fails with "No Node of Type … in range" (*Derived*).
- **`TeleportToPlayer`** and **`AnimatedTeleportToPlayer ( start , end )`** (6 uses, all
  `p_brgbos_stage3/4.st`).
  - Plays the start clip, then places the actor at a free spot near the player, and plays the end
    clip.
  - The spot is found by `0x10156570`: offsets of 75 and −60 relative to the player's view, raised
    64 and dropped to the floor with a 250-unit trace, tested with a full hull trace. Then it turns
    to face the player (*Derived*).
  - Fails with "Unable to find a teleport position".
- **`AnimatedTeleportToPosition ( "teleport" , 4 , start , end )`** (1 use). Teleports to a named
  position. The "%s" in its failure message suggests a name built from arg 1 and a number up to arg
  2 (*Open*).
- **`Hibernate`** (1 use, the Borg drone). Its `args` handler is a no-op (`0x100166c8` just
  returns), so `"walk"` is ignored.
  - It is a 10-state machine (`0x1017d598`) that clears actor flag `0x45` (`inalcove`) when it
    leaves.
  - It walks to the node, plays `alcove_deactivate`, holds `alcove_idle` until a roll exceeds the
    `hibernate` tendency, plays `alcove_activate` and succeeds (*Read*).
- **`UseAlarm ( "run" )`** (3 uses). From its state names: find a node of custom type `"alarm"`, run
  to it, play the node clip until it ends, rotate to the enemy, succeed. It fails if there is no
  node (*Derived*).
- **`Investigate ( "walk" , 5 , 0 , "patrol_search" , 3 )`** (2 uses, mission 10).
  - Sets actor flag 1 (`investigating`) and plays `snd_investigate`.
  - Sets a time limit of now plus arg 2, then walks to the noise with an arrival radius of 96.
  - Arg 5 is a further time at the spot (*Derived*, `0x10154320`–`0x101547ef`).
  - Needs `NOISE_HEARD`.
- **`SnipeEnemy ( 2.0 , 1.85 , 20 , 20 , 20 )`** (2 uses; class at `0x100472ec`).
  - Arg 1 is the aim time before the shot (`+0x58` → end at `+0x134`). That matches ArenaVM.
  - Arg 2 (`+0x5c`) is a second timer (`+0x138`). It probably freezes the aim point just before the
    shot, so the player can step out of it (*Derived*).
  - Args 3–5 (`+0x1d0..+0x1d8`) offset the aim point by a random 0 to 2× each value per axis
    (`0x1004674b`, *Read* arithmetic). The machine's `20,20,20` state misses on purpose; its
    `0,0,0` state doesn't. ArenaVM does the same since December 2026.
- **`MoveFromConeOfFire ( "walk" )`** (11 uses; class at `0x1017e5d5`).
  - The arg is the clip. The turn speed is set to **360** while moving (`0x1016d9b4`).
  - It only considers a player within **500** units (`0x1016dc50`).
  - The sidestep length was not found. ArenaVM's 96 stays an assumption (*Open*).
- **`CloseInOnEnemy`** (107 uses). Arg 2 is the success distance (`+0x90`, default **64**;
  ArenaVM's default is 256). Every data use gives a value, so this is cosmetic.

### Conditions

#### Shared facts (Read)

- **State flags** (actor `+0x5a8`):
  - `0x100` other died, `0x400` no path, `0x800` touched by the player.
  - `0x2000` damage threshold exceeded, `0x20000` in the player's way, `0x40000` steering failed.
  - `0x100000` enemy projectile close.
- **They are all cleared when the actor's state changes.** `0x100e9004` zeroes the word, and the
  same word on the actor's linked parts. It is called from the state evaluator (`0x100c7784`) when
  the next state differs, and from state start (`0x100c68a4`). So `OTHER_DIED` stays true until
  the actor leaves the state it was in. Whether this is the master layer or the behaviour-package
  layer is *Open*.
- **The type string at `+0x938` is written by the actor's `name` event** (Event `0x104e2040`,
  handler `0x101014d0`, "Specifies the name of this actor type"). It is set in the TIKIs (`name
  "Lurker"`), not by `actortype`. `OTHER_DIED` and `GROUP_HAS_THIS_NAME_LESS_THAN` compare it.
  - `events.json` misses `name`, `incoming_proj` and `notifyactors`; regenerate it.
- **Distance test** (`0x100c4cb4`): centre to centre, strict "less than". A height band is checked
  first, after which the distance is horizontal. A "flat" flag also makes it horizontal. A dead or
  missing target fails.

#### Per condition

| Condition (uses) | Original rule | ArenaVM | Confidence |
|---|---|---|---|
| `LEFT_CLEAR` / `RIGHT_CLEAR` / `REAR_CLEAR` (97 / 95 / 1) | Arg 1 = distance (required; data 64, 80, 96). A box trace with the actor's own size and clip mask from its origin to the right, left or rear. True if fully clear and a walk check there (`0x1011422c`) passes | Always true | Read (whether the direction is the facing or the move vector is Open) |
| `ACTIVATION_DELAY_DONE` (12) | time ≥ start (`+0xa74`, `startactivationtimer`, 10 uses) + delay (`+0xa70`, `setactivationdelay`) | Always true; both commands ignored | Read |
| `INCOMING_PROJECTILE` (20) | The shooter traces 1000 units at launch (`0x10352cac`) and sends `incoming_proj` to the actor hit. That actor stores the projectile and a time 0.1 s ahead. After that, the condition is true while a 1000-unit trace along the projectile's facing hits the actor | Always false | Read |
| `ENEMY_PROJECTILE_CLOSE` (16) | Set by `projectileclose` when the projectile's owner is hostile. Projectiles with `notifyactors 1` (21 TIKIs) send it each think to actors within 192 units | Always false | Read |
| `INCOMING_MELEE_ATTACK` (23, nasm9 only) | The enemy is a Sentient with `+0x358` set, and a 160-unit trace along its view hits the actor | Always false | Read (`+0x358` Open) |
| `NOISE_HEARD` (11) | Actor flag 0 (`noiseheard`), set by the `heardsound` event when the sound type is accepted | Always false | Derived; what clears it is Open |
| `DAMAGE_THRESHOLD_EXCEEDED` (10) | Damage summed over a window of `duration` seconds; state flag `0x2000` once the sum reaches `maxDamage` (`0x102ffa10`). Data: `setdamagethreshold 300 8`, `20 5`; `cleardamagethreshold` 5 times | Always false | Read |
| `CURRENT_NODE_COVERTYPE` (10, all `"wall"`) | The current node's cover type: 0 none, 1 crate, 2 wall. Maps call `setcovertype` 397 times | Always false | Read |
| `HEALTH_PERCENT_IN_RANGE` (12) | lo ≤ health/max × 100 ≤ hi, both ends included | Always false | Read |
| `ACTOR_FLAG` (11) | Looks the name up in the actor flag table | Always false | Read (needs named flags) |
| `WEAPON_IS_MELEE` (11) | The weapon's primary fire type is 3 (bullet 1, projectile 2, melee 3) | Always false | Read |
| `CURRENT_ENEMY_HAS_NUMATTACKERS_LESS_THAN ( 2 )` (8) | True with no group. Otherwise counts group members with actor flag `0x57` (`attackingenemy`) on the same enemy | Always false | Read |
| `GROUP_HAS_THIS_NAME_LESS_THAN` (4) | Counts group members whose `+0x938` name matches | Always false | Read |
| `ANY_ENEMIES_NEARBY` (5) | Any hostile in the actor list within range (strict, 3D). The player isn't in that list | Always false | Read (player exclusion Derived) |
| `HAVE_ARMOR` (3) | An armour object at `+0x29c` with an amount above 0 | Always false | Read |
| `CHECK_ENEMY_YAW_RANGE ( -80 , 80 )` (3) | The enemy's bearing relative to the actor's yaw lies in [a, b] | Always false | Derived |
| `NO_PATH` (13) | State flag `0x400`, set when a move finds no path (`0x1016854a`, `0x10169940`), cleared on a state change | Always false | Read |

#### Thresholds of conditions ArenaVM already evaluates

- **`RANGE`** (688 uses, *Read*).
  - Arguments: distance (required), height max, height min (defaults to minus the max), flat.
  - With no enemy it re-picks enemies and returns false.
  - The data uses `( x , 0 , 0 , 1 )` 11 times and `( 1500 , 100 , -100 )`.
  - ArenaVM uses "at most", origins, and ignores args 2–4.
- **`PLAYER_RANGE`** (51 uses, *Derived*): the same test against any player. Arg 2 is a ± height
  band, arg 3 flat.
- **`ENEMY_WITHIN_RANGE ( 32 , $RANGE_COWER$ )`** (4 uses, *Read*): min ≤ d ≤ max. ArenaVM
  treats 32 as the maximum.
- **`CHANCE`** (503 uses, *Read*): true when a random number is below p, as in ArenaVM. With arg 2
  = 1 it rolls **once per state**: after the first roll it is false until the state changes.
  ArenaVM rerolls every think. That form is used 22 times, in dodge states.
- **`CAN_SEE_ENEMY` / `CAN_SEE_PLAYER`** (67 / 3 uses, *Read*). They are cached and recomputed
  every 0.2–0.3 s.
  - Field of view **150°** (±75°, constructor `0x10119edc`).
  - Vision distance **1536**, capped by the world's far plane.
  - The trace (mask `0x40019`) goes from the eye to the target's centre, then to its top.
  - ArenaVM now follows this (T-03): `SensoryPerception::CanSeeEntity` `0x1011976c` runs the view test `0x101195ac`, the range test, then the two traces.
- **`IN_THE_WAY`** (60 uses, *Read*). The strategos (`0x102d9120`) sets state flag `0x20000` when
  the player:
  - is within 200 units, and that distance is at most 0.75 × the player's speed;
  - is moving towards the actor with a bullet or projectile weapon;
  - has the actor within ±30° of their view.

  A player's touch (`dotouch`) also counts. The condition reads `0x20000` or `0x800`. ArenaVM's
  test (96 units, about ±60°, no movement check) fires when the player merely stands next to
  someone.
- **Follow ranges** (*Read*).
  - Defaults: `followrange` 384, `followrangemin` 256 (ArenaVM matches); `followcombatrange` 512,
    `followcombatrangemin` 256. The combat pair applies while the actor has an enemy.
  - The target is the follow target, defaulting to the player. "Out of range" is d ≥ range.
- **`VALID_WORK_NODE_IN_RANGE`** (*Read*). It searches at most every 0.5–1.5 s and returns false
  in between. Node type masks: work 2, patrol `0x10`. Combat is `0x80` and cover 8 (next
  item); the custom condition's arguments are *Open*.
- **Fighting nodes** (*Read*). `VALID_COMBAT_NODE_IN_RANGE(range, from player = 96)` (`0x100f8e4c`,
  `0x100f8fac`) and `VALID_COVER_NODE_IN_RANGE(range, from enemy, from player = 96)` (`0x100f8ae8`,
  `0x102468c4`).
  - Combat: the node the present one's `target` names, if that is a combat node; else a search
    (`0x102443b8`). With none found the present node is dropped. The enemy needn't be in view.
  - Cover: needs an enemy, and a trace from the node to it that is blocked (fraction 0.9 or less).
    With none found the present node is kept.
  - A node qualifies if it has no `nodeid` or the character's own (`setnodeid`, 0 by default), lies
    within its `activationrange` or else the range, is at least 96 from the player and isn't
    reserved, the character's own present node included. The shortest walk wins.
  - The flag `usefollowrangefornodes` puts `followcombatrange` in place of the range (times 0.85 for
    cover); only Korban in m11l1a has it.
  - Reserved is a flag on the node (`+0x120`), with no time limit here. It is cleared when its holder
    takes another node (unless the condition's last argument is 0; no script passes it), is
    `killed` (`0x100d6d30`), runs `unreservecurrenthelpernode`, or in some patrol and hibernate behaviours.
    `walkto` and `ai_off` don't clear it: m4l1a's `cartDerail_chewer`, stopped by the script on the
    way to a near node, passes that one over and runs to the next, by the player.
  - *Assumed* in ArenaVM: a removed character holds no node.

### Assumed values

- **Player eye height: 85, not 88** (*Derived*). The cvar `sv_defaultviewheight` defaults to
  `"85"` (string at `0x10539a14`, registered at `0x1021f510`). The player code converts it to the
  player state's view height at spawn and in the move code (`0x102866bd`, `0x1028ca27`). Nothing
  in the data overrides it. ArenaVM's EF2 profile now uses `eye: 85.` (`engine/src/games/mod.rs`, T-14).
- **`Work` with no wait: 4 s is wrong** (finding B2). It works until the state machine moves on.
- **96-unit sidestep:** not found (B7, *Open*).
- **Teammates stopping 40 units from the player:** no 40 was found in the follow code. The DLL
  constants found are the steering arrival radius of 16 (`MoveRandomDirection`) and
  `CloseInOnEnemy`'s default of 64. `followrange`/`followrangemin` default to 384/256, and the
  combat pair to 512/256 (see C6). Keep 40 as an assumption (*Open*).

### Adaptive armour

Class at `0x10126244`. Per-hit path `0x1012457c` / `0x10124eb8`. *Read* unless marked.

- **Who has it.** Every actor using `models/aidata/borg/borg_aidata.tik` (`armor "AdaptiveArmor"`,
  `setFXlife ".30" "2.0"`).
- **What counts.**
  - Only hits from the Player are recorded (class check `0x101b76e4` against the `Player` class).
  - A means of death in the constructor's never-adapt list (`0x10123ffc` → `0x101265c8`) always
    does full damage.
- **The table is global**, shared by every Borg in the level, and holds at most **3** means of
  death (`0x10124d40` refuses a fourth).
- **The limit.** When a total first reaches **300** (`g_armoradaptionlimit`), it is marked adapted
  and `enemyadapted` goes to every actor.
- **An adapted hit does no damage at all.** While the whole-number total is over 300, the hit
  returns 0.0 (`0x10517e84`). That includes the hit that crosses the limit.
- **The shield effect.** An absorbed hit spawns a shield effect (`fx-borg-sheild-01..03`) about 15
  units out along the hit direction (offset *Derived*).
  - It lasts 0.15 s, or 1.0 s for one pair of means of death.
  - `setFXlife` overrides both; the Borg set 0.3 and 2.0.
- **Persistence.**
  - Each recorded hit updates a game variable named after its means of death. After the first, it
    adds the new running total rather than the hit's damage, so the stored figure grows faster than
    the real total (a quirk worth keeping for save compatibility).
  - `loadadaptiondata` runs 3 s after the first adaptive-armour actor appears. It reloads
    `phaser`, `vaporize`, `comp_rifle` and `vaporize_comp`.
  - `cleararmoradaptions` (`0x101022b8` → `0x10124888`, used twice in `p_brgbos_crippled.st`)
    empties the in-memory table only; the game variables stay (*Derived*).
- **Means of death.** The name table is at `0x103b65a0` (32-byte entries, 71 names), and both of
    its readers (`0x102131dc`, `0x1021323c`) count from 0 (`none`). So the never-adapt constants
    (`0x02`, `0x38`, `0x39`) are `suicide`, `imod_primary` and `imod_secondary`, and the long-effect
    pair (`0x0a`, `0x37`) is `explosion` and `vaporize_comp`. A new kind starts 0.1 above its first
    hit.
- **Also unread.** A second check (`0x101247a8`) is false once a total passes a fixed 200; what it
  gates is *Open*. `resistance` (130 data lines; the Borg boss's disabled state sets 75–95%) is
  ignored by ArenaVM, and its rule was not read (*Open*).

### Script commands (top of `cmd_gaps.json`)

| Command (calls) | DLL | ArenaVM |
|---|---|---|
| `flags` (62, state machines and scripts) | Entity `0x101d537c`: `+`/`-` set or clear bits at `+0x1d8` (`notarget` `0x10`, `god`, `autoaim`, `die_gibs`, `explode`, `blood`). Enemy selection skips `notarget` (*Derived*). Mostly `+notarget`/`-notarget` on Borg drones and the m5l2c turrets | Ignored, so hidden drones get shot at |
| `noise` (19) | Sent only to doors (m3l1b), so the Trigger variant (`0x10322468`) applies: the sound played when it is used (locked or open) (*Derived*) | Ignored |
| `getnextentity` (16) | Thread command (`0x1022e760`): the next entity with the same name (*Derived*). Loops over towers, snipers and door triggers in m10/m11 | Missing |
| `followcombatrange` / `followcombatrangemin` (15 / 10) | Actor `+0xaf4` / `+0xaf8`, defaults **512 / 256**. The follow conditions (`0x100f9ab0`, `0x100fa150`) use these instead of `followrange`/`followrangemin` while the actor has an enemy (*Read*) | Missing; the plain pair's 384/256 already match |
| `weather` (13) | `$world`: rain, rain_plain or snow, plus an intensity, sent to the client | Missing (rendering) |
| `setactivationdelay` (12) | Actor `+0xa70`. `ACTIVATION_DELAY_DONE` = time ≥ start + delay; `startactivationtimer` sets the start to now; both default to 0 | Condition always true |
| `allowfall` (11), `touchtriggers` (7), `immortal` (6, state machines) | Named actor flags `0x21`, `0x30`, `0x28` | Become aliases once named flags land |
| `attachanim` (10) | Plays a clip on the entity attached at a tag (the Idryll elites' shields) (*Derived*) | Done (T-28) |
| `addcustomthread` (9) | Only type `"damaged"` is used. The actor's damage handler (`0x100eb5c8`) runs that thread when hurt; an empty name clears it | Missing |
| `playerviewangles` (9) | Sets the player's view angles | Done (T-28) |
| `wait` sent to doors (9) | Trigger `0x10322a78`: the door's stay-open time (`+0x250`); −1 means stay open | `movers.rs` reads only the spawn key, so these doors close anyway |
| `childusebehaviorpackage` (8 + 8) | Arg 1 is the child's name, arg 2 the package | Done (T-17, December 2026) |
| `attach` (8) | Binds to a parent's bone (the m7l1b crate creature) (*Derived*) | Done (T-28) |
| `handlesdamage` (7) | Without it, a script object only runs its `ondamage` thread. With it, damage takes health (branch *Read*, `0x102e507c`) | Done (T-21) |
| `setbloodmodel` (6) | The effect spawned where the object is hit (*Derived*) | Done (T-28) |
| `ghost` (5) | Not solid, still drawn | Missing |
| `openportal` / `closeportal` (8 / 5) | Area-portal visibility only | No-op is fine unless the renderer culls by area |

## Open

- **Armour details.** Which of the three shield effects a hit uses, and what the second check at
  200 gates. Also the `resistance` rule (130 data lines).
- **`LEFT_CLEAR`/`RIGHT_CLEAR`/`REAR_CLEAR` direction:** the actor's facing or its move direction.
- **Flags and sounds.** What Sentient `+0x358` means (`INCOMING_MELEE_ATTACK`); what clears
  `noiseheard`, and how far sounds carry.
- **Node conditions:** the arguments of `VALID_CUSTOM_NODE_IN_RANGE`.
- **Losing an enemy** (*Read*, not built). `max_inactive_time` (`0x101031c8`, 30 s unless set; the Borg 15,
  teammates -1) limits how long an enemy may go unseen. Each enemy on the character's list is looked for every
  0.2 of that time, give or take half a second and at least 1 s apart (`0x10110658`); once one has gone
  unseen longer, the character has no enemy. But choosing one (`0x1010e128`) needs no sight of it, so
  the next choice may take the same one again. *Open*: which states choose, and how soon (the chooser has 35 callers, not traced). ArenaVM keeps an enemy
  while it lives and is within 1.5 times the sight range, and must see one to choose it: a time limit
  alone would make enemies give up where the original's may not. The same time puts a character that
  no player has seen to sleep (`0x10111530`); ArenaVM uses a distance.
- **State-flag reset:** whether it belongs to the master layer or the behaviour-package layer.
- **Behaviour details.**
  - Sidestep length in `MoveFromConeOfFire` (ArenaVM's 96 stays an assumption).
  - Teammates' 40-unit stop distance (no DLL source found).
  - `AnimatedTeleportToPosition`'s position naming.
  - `WatchEntity`'s argument 5 (a clip for turning, *Derived*).
- **`allowfall`** is read by the walk test (`0x101172dc`): a step may go down 33 units, or 1,000 with
  the flag. ArenaVM's characters take any drop. In 12 levels visited headless (December 2026) none
  met one deeper than 33, so the limit isn't built.
- Whether a script object with `handlesdamage` is removed at 0 health,
  and where the 6 counted `ai_off` calls go.
- **Not re-checked:** the other 40 or so deferred script commands (`alias`, `light_lightstyle`…).

### What this changes in DLL_GAP_ANALYSIS.md

- **`LEFT_CLEAR` family** is now *Read*, with handlers `0x100f51c4`/`0x100f54b4`/`0x100f4e84`. The
  argument is the trace distance.
- **`+0x938`** is written by the actor's `name` event (TIKI `name "…"`), not by `actortype`.
- **`OTHER_DIED`** (and every state flag) is cleared when the actor's state changes, not each
  think.
- **`+0xc24` is the movement component** (turn speed at `+0x48`). The enemy manager is `+0xc1c`.
  Finding 4's "the target comes from the actor's enemy manager (`+0xc24`)" has the right
  conclusion but the wrong offset: `WatchEntity`'s Begin saves the turn speed from `+0xc24` and
  takes the enemy from `+0xc1c`.
- **`WatchEntity` arg 2** is probably a turn speed (*Derived*), not a turn threshold.
- **Adaptive armour:** an adapted hit does no damage (that finding's open question). Only hits from
  the player count, and the table holds at most three means of death.
- **Assumed values (section 7):**
  - Player eye height is 85 (`sv_defaultviewheight`), not 88.
  - `Work` with no wait never ends on its own.
  - `followrange` 384 / `followrangemin` 256 match.
