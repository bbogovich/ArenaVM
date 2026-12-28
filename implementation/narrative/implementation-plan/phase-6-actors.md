# Phase 6 — Actors

Version 0.7.0, app `ArenaVM-ef2-0.7.0`. **First pass done.**

## Delivers

`.st` state machines, `.ai`, actor movement and combat, TIKI events, dialogue with lip-sync.

## Hand test

Crew talk and walk; enemies fight.

## As built

| Item | Where |
|---|---|
| Live skeletons: clips with events, crossfades, walking at each clip's travel speed | `src/arena/actors/mod.rs`, `rig.rs` ([actors](../architecture/actors.md)) |
| Facial morphs, lip-sync, blinking, head turns | `src/arena/actors/mod.rs` |
| `.cin` cinematics with cast, cameras, cuts and fades | `src/arena/actors/cin.rs`, `src/arena/script/acting.rs` |
| State machines: parse and run | `src/arena/actors/fsm.rs`, `src/arena/script/brain.rs` |
| Path-node navigation | `src/arena/actors/nav.rs` |
| Subtitles | `src/arena/viewer.rs` (`Subtitles`) |
| After 0.8.6: morph files with untouched vertices read, so lip-sync works (`62df245`); characters fade by opacity (`1473278`); characters follow node paths (`578ec73`) | `src/arena/actors/rig.rs`, `src/render.rs`, `src/arena/script/acting.rs` ([lip-sync](../features/lip-sync.md), [fading](../features/fading.md), [actors](../architecture/actors.md#paths)) |
| After 0.8.6: the transporter beam drawn over characters beaming in and out (`e24fcb9`) | `src/arena/script/world.rs`, `src/render.rs` ([transporter beam](../features/transporter-beam.md)) |
| After 0.8.7: `entry` and `exit` clip events told from `first` and `last` (`41bf7d0`, `17f8def`); characters' shots shown by their weapon's own effects, effect events on clips run (`b03b4dd`) | `src/arena/actors/rig.rs`, `src/arena/actors/mod.rs`, `src/arena/script/fx.rs` ([actors](../architecture/actors.md#clip-events), [weapon effects](../features/weapon-effects.md)) |
| After 0.8.7, in 0.8.8: health and vision distance from the character's archetype in `global/gameplay.gdb` (`2c54ed7`) | `src/arena/gameplay.rs`, `src/arena/script/acting.rs` ([gameplay database](../features/gameplay-database.md)) |
| After 0.8.8: a `turntoangle` past 180 finishes; spawners make items with no skeleton (not drawn) and play `spawneffectname` (`425d449`) | `src/arena/script/acting.rs` ([actors](../architecture/actors.md#death-and-spawning)) |
| After 0.8.8: models with no skeleton made in play drawn, spawners' paths read from inside `models/` (`09d4e3d`); sight and shots pass clip brushes that aren't solid (`3b6cc31`); `getstage` and the `SnipeEnemy` behaviour (`9a95dae`, not yet run in a level) | `src/arena/script/acting.rs`, `src/render.rs`, `src/collision.rs`, `src/arena/script/brain.rs` ([actors](../architecture/actors.md#state-machines), [rendering](../architecture/rendering.md#models-made-in-play)) |
| After 0.9.0: a spoken line's expressions cleared by the next whole one, `MORPH_Base`/`exp_Base` and the line's end, lid and brow ones layered (assumed); `ARENAVM_MORPH`, `ARENAVM_TRACE_SHAPES`; the mouth shapes checked and found right (`c07ec7f`, merged `8f639c3`). `level_ai(0)` holds every character's AI (`2d3e1ae`). After 0.9.1: characters fire volleys from the gameplay database's `Hold` objects at the weapon's own rate, with the hold's spread (unit assumed) and hits against a box about the target (assumed) (`5940b9d`); `groupattack` and `setnodeid` node sets (`574e002`) | `src/arena/actors/mod.rs`, `src/arena/script/acting.rs`, `brain.rs` ([lip-sync](../features/lip-sync.md), [actors](../architecture/actors.md#state-machines)) |
| After 0.9.2, in 0.9.3: characters the player walks into give way if `pushable` and not enemies (inferred; distance and speed assumed; not verified in a real run) (`7eb72a5`) | `src/arena/script/acting.rs`, `src/arena/actors/mod.rs` ([pushing characters aside](../features/pushing-characters.md)) |
| After 0.9.3, in 0.9.4: a character left in the air with its AI on falls to the floor below at 600 units a second (assumed), for flying creatures spawned where their flight ends (`38f7dc8`) | `src/arena/script/acting.rs`, `world.rs` ([characters left in the air](../features/falling-characters.md)) |
| After 0.9.4, in 0.9.5: characters thrown by push triggers and stopped by monster clips, not player clips (`5e4bff7`); a clip's `loopsound` lasting while its clip plays, self-handing clips going round, late frame events (`6eead51`); `ARENAVM_TRACE_ACTORS`/`_STATES` (`37f91fa`); held-up walkers rest, walks stop 40 units from the player (assumed), pushed teammates step sideways (`83c54d7`); work clips for the node's `wait` (4 s assumed), patrols without pauses, player-clip forcefields passed (`9c18211`); held weapons fade with their holder (`082c2ca`) | `src/arena/script/acting.rs`, `brain.rs`, `src/arena/actors/mod.rs`, `src/collision.rs` ([AI movement](../features/ai-movement.md), [clip sounds](../features/clip-sounds.md), [trace hooks](../features/trace-hooks.md)) |
| After 0.9.5, from the game DLL read statically: named actor flags, `OTHER_DIED`, `ACTOR_FLAG`, `notarget`, `cannotuse` and the cone of fire (`eaeb098`); `torsoAimAndFireWeapon`'s four arguments, pre-fire before aiming, aiming until a clear shot (`7a16948`); `Work` ending with its clip, its `wait` or never, with the node's entry and exit threads (`aa96a4e`); sight within 75 degrees either side and 1536 units, rechecked every 0.2 to 0.3 s (`2fc2c6c`). Also: a pushed teammate stepping clear of the player's box (`e19ae80`); the player's stand-in (`2fc2c6c`) | `src/arena/actors/mod.rs`, `src/arena/script/brain.rs`, `acting.rs`, `world.rs` ([named actor flags](../features/actor-flags.md), [enemy combat](../features/enemy-combat.md), [AI movement](../features/ai-movement.md), [sight](../features/sight.md), [the player's stand-in](../features/player-stand-in.md)) |

Result: 1,054 characters across the levels have a state machine; enemies patrol, notice,
approach and fire. Until `62df245` no character's morph file loaded, so no mouth moved; the developer has since
confirmed lip-sync by hand. Gaps: many behaviours hold position; conditions about unimplemented things are
false; characters' shots are instant (shown by their weapon's effects since `b03b4dd`); effect events run on
every skeletal model's clips, but attached models and render effects on clips don't run; only health
and vision are taken from the gameplay database for characters, and since `5940b9d` the `Hold` objects for their fire
([enemy combat](../features/enemy-combat.md)).
