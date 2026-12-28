# Actors

Characters and animated props in play: their clips, walking, faces and lip-sync, the game's own
`.st` state machines, getting around the map, and armature cinematics. Plan phase:
[6 Actors](../implementation-plan/phase-6-actors.md) (first pass). Files:

| File | Role |
|---|---|
| `src/arena/actors/mod.rs` | `Actor`: body and torso clip tracks with crossfades, walking, turning, head watching, morph targets, lip-sync, blinking, skinning |
| `src/arena/actors/rig.rs` | `Rig`: the character as data (see [models](models.md)) |
| `src/arena/actors/fsm.rs` | Parses `.st` state machines and their shared `.ai` parts into `StateMap` |
| `src/arena/actors/nav.rs` | `Nav`: the map's path nodes as a graph; edges tested on first use; routes |
| `src/arena/actors/cin.rs` | `.cin` armature cinematics and `.kfc` camera paths |
| `src/arena/script/acting.rs` | Per-frame running of characters (`tick`, `think`: noticing, walking, lifts, falls) |
| `src/arena/script/acting/bodies.rs`, `acting/spawning.rs` | Rigs, bodies and their parts, the map's cast, a body changed in play; spawners and the player's stand-in |
| `src/arena/script/acting/commands.rs`, `acting/speaking.rs` | Script commands that act on a character; spoken lines and the mouth |
| `src/arena/script/acting/clip_events.rs`, `acting/carrying.rs` | What a clip's events do; carried weapons and attached models |
| `src/arena/script/acting/harm.rs`, `acting/pushing.rs` | Harm and what a shot finds; bodies in each other's way |
| `src/arena/script/acting/cinematics.rs` | Armature cinematics |
| `src/arena/script/brain.rs` | Runs the state machines: states, conditions, behaviours; characters' fire volleys and shots (`Hold`, since `5940b9d`) |
| `src/arena/gameplay.rs` | The gameplay databases (`global/*.gdb`) a definition's `archetype` names its figures from (since `2c54ed7`) |

The state machines are the game's. ArenaVM implements what their words mean; no behaviour is
written per character.

**Items.** Realizes A-GEN-007.

## Architecture Overview

### Data flow

```mermaid
flowchart LR
    MAP["map entities"] --> PC["acting::place_cast"]
    PC --> RIG["acting::rig_for → Rig"]
    RIG --> GB["acting::give_body → Actor"]
    GDB["global/*.gdb → World::gameplay"] -->|"archetype: health,<br/>visiondistance"| GB
    GDB -->|"Hold + weapon archetype"| WI["acting::weapon_info → Weapon::hold"]
    WI --> BR
    GB --> NB["World::new_bodies → Scene::add_live"]
    ST[".st / .ai files"] --> SM["brain::state_map → fsm::StateMap"]
    SM --> BR["Brain: master and package layers"]
    PN["path nodes in entities"] --> NAV["Nav::from_entities"]
    SCR["level script commands"] --> AC["acting::command"]
    AC --> ACT["Actor"]
    BR --> ACT
    NAV --> BR
    SKM[".skm morph files"] --> MP["Morphs::parse (-1: no morph vertex)"] --> RIG
    LIP[".lip files"] --> LP["parse_lip → Lip"] --> ACT
    DLG[".dlg"] --> SUB["subtitles"]
    CIN[".cin + .kfc"] --> CR["CinRun: cast, clips, camera cuts"]
    ACT --> SK["Actor::skin → live mesh"]
```

### Logic flow: one frame of characters

```mermaid
sequenceDiagram
    participant T as acting::tick
    participant C as tick_cinematic
    participant B as brain::think
    participant A as Actor
    T->>C: run the cinematic, if any (cast clips, camera)
    loop each character
        T->>B: think (every 0.1 s, within 4000 units of the player, AI on, no cinematic)
        B->>B: rules → next state; behaviour → walk, face, play clip; torso volley (aim, pre-fire, fire, post-fire)
        T->>A: walk along route at the clip's travel speed
        T->>A: left in the air with AI on and nothing holding it: fall towards the floor at 600 units/s (assumed, since 38f7dc8)
        T->>A: advance tracks → clip events (sounds, speech, morphs, weapon changes, shots via brain::fire, blows, anim, effects)
        T->>A: face: morph targets, lip-sync, blink; head turns to target
        T->>A: skin (only within 6000 units of the camera, DRAW_DISTANCE)
    end
    T->>T: fx::tick (effects and emitters, since b03b4dd)
```

### Clip events

A clip's events come from its definition (`rig::sections`). When each goes off (`When`):

| Word | `When` | Goes off |
|---|---|---|
| `first`, `start` | `First` | As the clip starts, and each time a looping clip comes round |
| `entry` | `Entry` | Once, as the clip is entered (since `17f8def`; before, as `first`) |
| `last`, `end` | `Last` | When the clip ends; on a looping clip, once per cycle (since `41bf7d0`) |
| `exit` | `Exit` | When the clip is left, finished or replaced (since `41bf7d0`; before, as `last`) |
| `every` | `Every` | Each frame |
| a number | `Frame(n)` | At that frame; one past the clip's last frame goes off as the clip ends (since `6eead51`, **inferred**: the tricorder's ten-frame `raise` sounds on frame 13) |

`Actor::play` keeps a replaced clip's `exit` events in `Actor::pending`; `Actor::advance` hands
them back before the new clip's. A `( ... )` block on the line after an event is kept as
`ClipEvent::block`, and emitters in `init { client { } }` as `Rig::emitters` (`EmitterDef`).
`acting::apply_event` runs the event: `sound` and `loopsound` through `fx::sound_event`
([weapon sounds](../features/weapon-sounds.md)); `anim` plays the named clip next; `shoot`, and
for the player's hands `ready` and `changemode`, go to the arsenal
([weapon animations](../features/weapon-animations.md)); commands it doesn't know go to
`fx::clip_event` ([weapon effects](../features/weapon-effects.md)).

Since `6eead51` a clip's `loopsound` goes into `World::clip_loops` and lasts while that clip
plays (`end_clip_loop` ends it when the clip is left or has ended; not saved), and a clip whose
`last anim` names itself goes round with `Track::repeat` instead of being left and entered again,
so its `exit` events wait until it really is left ([clip sounds and the tricorder's
scan](../features/clip-sounds.md)).

### State machines

| Piece | Meaning |
|---|---|
| Master layer | The character's own map (`masterstatemap`) |
| Package layer | A behaviour package the master switches in (`usebehaviorpackage`) |
| State | Behaviour, torso behaviour, animation, time limit, rules |
| Rule | Conditions that move the character to another state |
| Think | Every 0.1 s (`THINK`); looks for enemies every 0.5 s (`LOOK`); vision 1536 units (`VISION`; 1500 before `2fc2c6c`) unless the definition's `visiondistance` or, since `2c54ed7`, its archetype's sets it, capped by the far plane, within 75 degrees either side of its facing (since `2fc2c6c`); idle beyond 4000 units of the player (`ACTIVE_RANGE`) |
| Flags | Since `eaeb098`, named actor flags by the game's own names (`Actor::flags`), set by `setactorflag`, `setturretmode`, `disable`, `cripple`, `in_alcove`, `notifyothersatdeath` and `flags +x/-x` from a definition, a script or a state machine, and kept in saves ([named actor flags](../features/actor-flags.md)) |

Behaviours with a stand-in: closing in on an enemy or the player, wandering, backing away,
helper nodes, patrol and work, the fire volley (`torsoAimAndFireWeapon`, below), attacks (`doattack`, `simplemelee`, `stationaryfirecombat`,
`dobeamattack`), playing an animation, and since `be65fb2` and `bf08712` going to a lift
(`GotoLiftPosition`) and stepping out of the player's way (`MoveFromConeOfFire`). Behaviours with
no stand-in hold position: strafing, cover, dodging, alarms, leaps, teleports. Conditions about
things that don't exist yet (bone damage, damage type, incoming fire) are false;
`PLAYER_IN_CALL_VOLUME` and `IN_THE_WAY` answer since `be65fb2` and `bf08712` (below).
Since `eaeb098` `TURRET_MODE`, `DISABLED`, `CRIPPLED`, `IN_ALCOVE` and `ACTOR_FLAG` read the named
flags; `OTHER_DIED` holds from the death of a character of the same kind (its definition's `name`)
that had `notifyothersatdeath` until the machine next enters a state; `IN_CONE_OF_FIRE` and
`IN_PLAYER_CONE_OF_FIRE` follow the game DLL's rule (an aimer within 5 degrees in yaw, nearer than
128 or `setcheckconeoffiredistance`); a `notarget` character is never picked as an enemy, and
the player's Use passes a `cannotuse` one by.

Since `2fc2c6c` sight (`Context::sees`, for picking an enemy, `CAN_SEE_ENEMY`, `CAN_SEE_PLAYER`
and the shoot and attack conditions) has the game DLL's range (1536, capped by the far plane),
field of view (75 degrees either side of the body's facing) and a line to the target's middle or
top, and what was seen holds 0.2 to 0.3 s (`Brain::sight`). The volley's clear-shot test and
`SnipeEnemy` use the line only (`Context::line_clear`) ([sight and the cone of
fire](../features/sight.md)). These rules come from reading the DLL statically; see
[deviations](../deviations/index.md#values-taken-from-the-game-dll).

Since `2d3e1ae` a script's `level_ai(0)` holds every character's AI: `World::ai_held` is set,
and `brain::think` returns at once for every character until `level_ai(1)` clears it, so no
state machine runs, poses or moves anyone. `ent-training_weap1` says `level_ai(0)` while the
holodeck grid fades and `level_ai(1)` after; before, the command was counted as deferred and
ignored, and the six mercenaries fired from the first frame.

Since `9a95dae` two more pieces run. The torso behaviour `SnipeEnemy` (snipers) turns the
character to its enemy for the first argument's seconds (2 if none), then fires once and
succeeds; it fails as soon as the enemy is out of sight. How its arguments are read is
**assumed**. The script command `getstage` answers the stage the character's state machine has
reached (`Brain::stage`, moved by `gotonextstage` and `gotostage`; 0 with no state machine), which
boss scripts read. Neither has yet been run in a level that uses it.

### Fire volleys and shots

Since `5940b9d` characters fire at the rate and spread the data gives
([enemy combat](../features/enemy-combat.md)). `acting::weapon_info` reads the actor weapon's
definition once: its `archetype`, `bulletcount` and `Weapon::refire` (the length of its clip with a
`shoot` event), and `Hold::read` takes the gameplay database's `Hold<archetype>` object. The torso
behaviour `torsoAimAndFireWeapon` runs `Context::volley` while the character has an enemy, in
sight or not. Since `7a16948` its four arguments are read (`VolleyArgs`: 1 fire without a clear
shot, 2 aim only, 3 repeat, 4 fail without a clear shot) and its order is the game DLL's:

```mermaid
stateDiagram-v2
    [*] --> PreFire: torsoAimAndFireWeapon, an enemy, a pre-fire clip, not aim only
    [*] --> Aim: otherwise
    PreFire --> Aim: pre-fire clip ended
    Aim --> Aim: time (or clip) not up, or no clear shot and no arg 1 or 4
    Aim --> Aim: aim only (arg 2): aim again
    Aim --> Fire: time up and a clear shot (or arg 1)
    Aim --> [*]: time up, no clear shot, arg 4 → fails
    Fire --> Fire: ShotCount not reached or FireTime not up, clip again
    Fire --> PostFire: enough shots, time up, or one play
    PostFire --> [*]: clip ended → succeeds
    PostFire --> PreFire: arg 3 → again
```

With no enemy at all it fails (**assumed**). Before `7a16948` it aimed first, then pre-fired, and
failed as soon as the enemy left sight.

The fire clip's `fire` events call `brain::fire`, which fires nothing until `Actor::weapon_ready`
(the last shot's time plus `refire`), so a clip that asks every frame fires at the weapon's rate.
Shots leave from about chest height (`HEIGHT` = 56) with a random aim error of up to the hold's
`spreadx`/`spready` in units at the end of its range (since `42a33d3`), a sniper's spread
narrowing from `InitialSpreadX` by `SpreadMultiplier` a shot (`Actor::spread_now`). A weapon that
names a projectile launches it (`arsenal::launch`); otherwise each of its `bulletcount` pellets hits
if its line meets `TARGET_BOX` (32 wide, 92 tall about the target's feet, **assumed**) before a
wall (`arsenal::ray_box`). Before, the fire clip looped and every shot hit on a fixed 50% roll,
about 20 shots a second for a mercenary shotgun. Skill doesn't change enemies.

Since `3b6cc31` their sight (`Context::sees`) and their shots (`brain::fire`) are traced
with `shot_sweep`, so clip brushes that aren't solid don't block them
([shots and clip brushes](collision-movement.md#shots-and-clip-brushes)). Since `b03b4dd` `brain::fire` shows each one with its weapon's own firing effects
(`fx::weapon_fire`: muzzle flash, beam, impacts); only a weapon that shows nothing gets a line.
Projectiles show only their trails; grenade and torpedo models aren't drawn (known gap).

### Groups and node sets

Since `574e002` a state machine's `groupattack` (`Context::group_attack`) gives the character's
enemy to every live character with a brain in its `setgroupid` group that has none, marked
`Brain::told_enemy`; `look_round` keeps a told enemy while it lives, out of sight or not, until
`clearcurrentenemy` or `forgetenemies`. Before, `groupattack` was bookkeeping that did nothing, so
in `ent-training_weap1` only the nearest of six mercenaries engaged.

A character with a node id (`setnodeid`, a map key, or a script command kept as that key since
`574e002`; before, the command was deferred) uses only helper nodes whose `nodeid` is the same or
that have none (`Nav::helper`'s `node_id`, from `Context::node_id`): for `work`, patrol and the
`VALID_…_NODE_IN_RANGE` conditions, not lift nodes. That this is the rule is **inferred** from the
maps, which give each placed character its own set of combat nodes.

### Lifts and the player's way

Since `3947729`, `c8c725d`, `be65fb2` and `bf08712` teammates ride lifts with the player
([characters on lifts](../features/characters-on-lifts.md)):

| Piece | What it does |
|---|---|
| Riding | When anything solid that a script moves has moved, `World::tick` calls `World::carry_riders`: each character (an actor rig, not bound, not on a script move of its own) standing on it, by `World::carried`'s real-shape test, moves with it. Since `aa96a4e` standing means the platform's top anywhere up to 8 units under the feet (`RIDE_GAP`, **assumed**), for characters a script places a little over a floor |
| Footing | The game loop rebuilds collision (`apply_collision`) when `World::collision_dirty` is set, before `acting::tick`, so a walking character on a lift finds the lift where it is now |
| `PLAYER_IN_CALL_VOLUME` | True while the player stands in a call volume that names this character in its `requiredentity`, or names no one (`World::call_volume_for`) |
| `GotoLiftPosition` | Takes the helper node that targets that volume with the lowest `priority`, skipping nodes another character holds (`Nav::lift_node`), holds it and walks there |
| `IN_THE_WAY` | True within 96 units of the player and within 60 degrees either side of where the player faces (`Context::in_the_way`; both **assumed**) |
| `MoveFromConeOfFire` | Walks 96 units to the first clear of: away from the player's line, the other side, the two diagonals ahead, straight ahead; fails if none is clear |
| Pushed aside | Since `7eb72a5`, after the characters' frame `acting::push_aside` moves any `pushable` (`Actor::pushable`, true unless a script says `pushable 0`), non-enemy, live, shown, solid character the player walks into: within 34 units across and 64 up or down, in the walking direction (cosine 0.3 or more), at the profile's walking speed times the push, straight on, else to one side, else the other, the first its body box can sweep. Since `83c54d7` at the running speed, off the player's line first (its own side, the diagonal, straight on, the other side); since `e19ae80` "within 34 units" is measured along each axis, so it steps on until the two boxes no longer meet. **Inferred** from `m3l2`; distances **assumed**; seen in a hand walk round Chang in `m1l1a` ([pushing characters aside](../features/pushing-characters.md)) |
| The player inside a character | Since `cb55b46` and `31d1730` a character body the player's sweep starts inside doesn't stop a move away from its middle; a move further in is stopped ([character clips and bodies](../features/character-clips.md)) |

### Walking, working and patrols

Faults seen in a hand test of `m1l1a` with the new trace hooks were fixed in the `ai-movement`
branch (`83c54d7`, `9c18211`, `082c2ca`; merged `46c4db7`; [AI movement](../features/ai-movement.md)):

| Piece | What it does |
|---|---|
| Personal space | `acting::crowds(from, to, player)`: a step that closes in to within `PERSONAL_SPACE` (40, **assumed**) of the player. In `think` a character's own walk stops there, arriving if its goal was the player's spot; others wait for the way to clear |
| Held-up walkers | A walker that didn't move stands in its resting clip and walks again when it can; a new package state ends the machine's own walk unless the new behaviour walks; a failed walk rests (`brain.rs`). A script's walk goes on |
| `work` | `Context::work_at_node`: runs the node's entry thread (`setnodeentrythread`), faces the node's `angle` and plays its `setnodeanim` clip; since `aa96a4e` it ends as the game DLL's `Work` does (`NodeWork`): when the clip has played once for a `waitforanim` node, after the node's `wait`, and otherwise never, until the state machine moves on; then the node's exit thread runs. From `9c18211` to `aa96a4e` a node with no wait was worked 4 s (`WORK_TIME`, assumed); before `9c18211`, `work` was done at once, so the machine cycled CORE, PATROL, WORK every think |
| Patrols | `Context::extend_patrol`: nearing a node, the way on to its target is added to the walk, so the patrol doesn't stop (**inferred**); at the chain's end the walker stands (**assumed**). A walk to where the character already stands starts no clip |
| Clips for characters | `tick_all` moves characters with `Solid::for_characters(true)`: player clips (and player-clip-only inline models, such as `m1l1a`'s `forcefield_blue1`) let them through, monster clips stop them (since `5e4bff7`, `9c18211`; [character clips and bodies](../features/character-clips.md)) |
| Held weapons | `carry_weapon` gives the weapon its holder's opacity each frame; `tick_all` removes it with its holder (`082c2ca`), so it goes when its holder beams out |
| Thrown characters | `pushed_by_triggers`: a push trigger throws or blows a character (`Actor::thrown`, under gravity until it lands; since `5e4bff7`, [push triggers](../features/push-triggers.md)) |

### The player's stand-in

Since `2fc2c6c` a script's `fakeplayer` makes a character named `fakeplayer` at the player's feet,
facing the player's aim, in the player's model (or `models/char/munro.tik`, **assumed**), with its
AI off (`acting::make_player_stand_in`); `removefakeplayer` removes it, and `model` given to a
character changes its body where it stands (`acting::change_body`). Scenes move and voice the
stand-in as any character; `m1l1a`'s lift camera follows it ([the player's
stand-in](../features/player-stand-in.md)).

### Characters left in the air

Since `38f7dc8`, in `acting::think` after the walk and before the turn, a character with its AI
on and a state machine, not walking, not bound, not on a script move (`World::moved_by_script`),
shown and alive, with a floor within 4096 units below and no footing within 2 units, sweeps its
body box (`BODY_CENTER`, `BODY_HALF`) down by `FALL_SPEED` (600 units a second, **assumed**) times
the frame time and stops where the sweep does. It is for flying creatures that the scripts' fly-in
(`globalFlyin_SpawnLaunch`) spawns where their flight ends, in the air (`m4l1a`'s shuttle bay);
the flight itself isn't played ([characters left in the air](../features/falling-characters.md)).

### Health and sight from the gameplay database

Since `2c54ed7`, `give_body` looks up the definition's last `archetype` in `World::gameplay`
(every `global/*.gdb`, read by `Gameplay::load` at `start_level`). The object's `health`, when
above 0, replaces the definition's `health` (the Stalker: 1800 against 40), and its
`visiondistance` the brain's vision. A map's `health` key and a script's `health` command come
later and still override. Since `5940b9d` the `Hold<weapon archetype>` objects drive characters'
fire (above). The database's `playerhatemodifier`, `PainChance` children and weapon
objects (the weapons' own damage figures) aren't used. Feature page: [gameplay database](../features/gameplay-database.md).

### The player's body

While a level is played through a cued camera without holding the player
(`World::played_through_camera`, since `bde9ede`), `acting::tick_player_body` draws the player:
a `playerbody` entity with an actor (AI off) made from `World::player_model` on first use and
kept in `World::player_body`, stood at the player's feet with the player's yaw, playing `run`
while moving and `idle` otherwise. It is hidden at other times and left out of saves. Feature
page: [fixed-camera levels](../features/fixed-camera-levels.md).

### Faces

Morph targets come from `.skm` files (`Morphs::parse`): a table giving each mesh vertex its
morph vertex, and each named target's offsets. A vertex no target moves is marked `-1` and kept
as `u32::MAX`, which finds no delta; until `62df245` such files were refused, so no character
had targets and no mouth moved. Expressions in the definition name sets of targets with weights.

A line's `.lip` file, found beside its sound (`acting::say`), gives rows of shape names that
`Actor::face` reaches at 20 a second (`LIP_RATE`): one mouth shape at a time (`is_mouth`),
`morph_mouth_base` and `morph_eyes_base` to rest, anything else a shape or expression. Shown
weights ease towards what is asked at `MORPH_RATE` (14 a second). Since `c07ec7f` (merged as
`8f639c3`) a line's expressions are tracked in `Actor::lip_shapes`, each with whether a whole
expression (any shape not a lid or a brow) set it: a whole expression clears the line's earlier
whole ones and replaces them, lid- and brow-only ones go on top (**assumed**), and `MORPH_Base`,
`exp_Base`, `exp_morph_base`, the line's last row and the next line clear them all
(`clear_lip_shapes`). Before, expressions stayed set after their line and piled up. Shape
offsets are in the frame of the bone each vertex is weighted to and are added to the vertex's
bone offsets before skinning; checked shape by shape, with no jaw bone in the rigs.
`ARENAVM_MORPH` pins every face's shown weights to given shapes, and `Actor::shape_report`
(printed with `ARENAVM_TRACE_SHAPES`) says where each shape moves the face. Blinks are scheduled; the head
turns towards a watch target at up to 360°/s. Speech said twice in quick succession, once for
the face and once for the sound, plays once. Feature page:
[lip-sync and face morphs](../features/lip-sync.md).

### Paths

`followpath(path)` and `blindlyfollowpath(clip, flag, path)` on a character (`acting::command`,
since `578ec73`) walk the chain of nodes that `path` starts, linked by `target`
(`World::chain_nodes`), as a `Walk` along the node origins, playing `clip` (`walk` when none is
given; the flag is not read). The walk trusts the path to be clear (`careful: false`). A script
waiting for the character waits until the end of the path, since a walking character is busy
(`acting::busy`). A path name with no entity counts in `World::missing_targets`. Things that are
not characters follow spline paths instead (`Ent::follow`, see
[death threads and spawning](../features/death-threads.md)).

### Fading

A character's opacity is its entity's (`Ent::alpha`), set by `alpha`, `fadein`, `fadeout`,
`fade` and `displayeffect TransportIn`/`TransportOut` (1.5 s, `TRANSPORT_TIME`, **assumed**).
`World::fades` lists every showing entity below full opacity, a character's carried weapon with
it, for the renderer. Feature page: [fading](../features/fading.md).

### Death and spawning

A character dies when its health first drops to zero (`World::hurt`), with or without a state
machine: its brain, walk and turn stop, it stops being solid and plays a `death…` clip, and
`World::died` runs its `killthread` and, if it was the last of its group alive, the group's
`groupdeaththread`. Spawners make characters through `spawn_from`, which replays the spawner's
`spawnkey:` commands on the new character. Since `425d449` a spawner whose model has no skeleton
but is an item makes a pickup (class `item`, not solid), and the spawner's `spawneffectname` plays
on what it spawns as a `displayeffect`. Since `09d4e3d` the spawner's `modelname` is read from
inside `models/`, and such models, and static models a script spawns (`spawned`), are drawn
(`show_prop`; [rendering](rendering.md#models-made-in-play)). See
[death threads and spawning](../features/death-threads.md).

A turn to an angle (`turntoangle`) counts as finished when the facing is within half a degree of
the angle taken round the circle, so angles past 180 (`turntoangle 280`, the same heading as
−80) finish; before `425d449` they never did, and `m1l3`'s opening scene stalled on one.

### Cinematics

A `.cin` names actors, the long clips they play and the cuts between cameras. Each camera's path
is a `.kfc` file with one sample per frame, played at 20 frames a second (`CIN_RATE`). While a
cinematic runs (`World::cin_run`) saving is blocked and the AI does not think.

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Conditions, ranges, turning and fighting spots follow the game DLL | [decision rules](../features/decision-rules.md) |
| Dodging, blocking with shields, leaping, close combat | [dodging and blocking](../features/dodging-blocking.md) |
| The Borg learn the player's weapons (`src/games/ef2/adapt.rs`) | [adaptive armour](../features/adaptive-armour.md) |
| Noises are heard; alarms are used (`script/noise.rs`) | [hearing and alarms](../features/noise-alarms.md) |
| Characters answer Use and remark in fights (`script/talk.rs`) | [talk](../features/talk.md) |
| Boss health bars, shields and behaviours | [bosses](../features/bosses.md) |
| The dead dissolve or are removed (`script/remains.rs`) | [remains](../features/remains.md) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `Actor` | `actors/mod.rs` | Tracks, walk, turn, head, face weights, lip, health, actor type, weapons, `brain`, `scripted_until`; since `5940b9d` `weapon_ready`, `shots`, `spread_now` |
| `Actor::play`, `play_torso`, `rest`, `morph`, `unmorph`, `speak`, `advance`, `skin` | `actors/mod.rs` | Per-character operations |
| `Actor::face_report` | `actors/mod.rs` | Mesh height, lip row reached, shapes in the rig and shown, for `ARENAVM_TRACE_FACE` |
| `Actor::lip_shapes`, `clear_lip_shapes` (private) | `actors/mod.rs` | Shapes a spoken line's expressions set, and whether a whole expression set each; cleared all, or only the whole ones (since `c07ec7f`) |
| `Actor::shape_report`, `pinned_morph` (private) | `actors/mod.rs` | Where each of the rig's shapes moves the face, for `ARENAVM_TRACE_SHAPES`; `ARENAVM_MORPH`'s pinned shapes (since `c07ec7f`) |
| `Lip`, `is_mouth`, `LIP_RATE` (20), `MORPH_RATE` (14) | `actors/mod.rs` | Lip rows; mouth shapes; rates of the face |
| `Walk` | `actors/mod.rs` | A walk over a list of points: clip, clip after, careful, stalled |
| `Morphs`, `Morphs::parse` | `actors/rig.rs` | `.skm` file: per-vertex morph vertex (`u32::MAX` for `-1`), count, targets |
| `Track` | `actors/mod.rs` | A clip being played: time, looping, events |
| `Actor::pending` | `actors/mod.rs` | `exit` events of clips that were left, handed back by the next `advance` |
| `When`, `ClipEvent`, `Block`, `EmitterDef`, `Rig::emitters` | `actors/rig.rs` | When an event goes off (`Entry`, `Exit` since `41bf7d0`); an event with its `( ... )` block; emitters a definition sets up |
| `apply_event` | `script/acting.rs` | Runs one clip event; unknown ones go to `fx::clip_event` |
| `parse_lip`, `parse_dialogue` | `actors/mod.rs` | `.lip` rows of shapes; `.dlg` lines (used for subtitles) |
| `StateMap`, `State`, `Rule`, `Cond`, `Call` | `actors/fsm.rs` | Parsed state machine |
| `fsm::expand`, `parse_packages` | `actors/fsm.rs` | Includes and defines; behaviour packages |
| `Nav`, `Nav::route`, `nearest`, `helper` | `actors/nav.rs` | Path-node graph, routes, helper nodes; `helper` keeps to a character's node id (`Node::id` from `nodeid`) since `574e002` |
| `Nav::lift_node`, `Node::priority` | `actors/nav.rs` | The lift helper node a character takes, by `priority`, one character a node (since `be65fb2`) |
| `Context::in_the_way`; `gotoliftposition`, `movefromconeoffire` | `script/brain.rs` | `IN_THE_WAY` and the side to step to (since `bf08712`); the lift and step-aside behaviours |
| `World::carry_riders`, `World::call_volume_for` | `script/world.rs` | Characters carried by what they stand on (since `3947729`); the call volume that wants a character (since `be65fb2`) |
| `cin::parse`, `parse_kfc`, `sample` | `actors/cin.rs` | Cinematics and camera samples |
| `place_cast`, `give_body`, `rig_for`, `spawned` | `script/acting.rs` | Put characters and props in the world; `give_body` applies the archetype's health and vision |
| `show_prop` | `script/acting.rs` | A model with no skeleton made in play, queued to be drawn (since `09d4e3d`) |
| `tick_player_body`, `World::player_body` | `script/acting.rs`, `script/world.rs` | The player drawn in their model while played through a camera (since `bde9ede`) |
| `Gameplay`, `Object`, `World::gameplay` | `gameplay.rs`, `script/world.rs` | Gameplay databases by object name; loaded per level (since `2c54ed7`) |
| `spawn_from`, `run_spawners`, `SPAWN_KEY` | `script/acting.rs` | Spawners (`func_spawn`): fired, or `spawnnow` |
| `acting::command` | `script/acting.rs` | Character commands from scripts (`anim`, `walkto`, `runto`, `warpto`, `headwatch`, `morph`, `playdialog`, `ai_on`, `ai_off`, `statemap`, `giveactorweapon`, `actortype`, `health`, `followpath`, `blindlyfollowpath`, …) |
| `acting::tick`, `report`, `busy` | `script/acting.rs` | Per-frame running (and `ARENAVM_TRACE_FACE`); text report for traces; walking or turning |
| `push_aside` (private), `Actor::pushable`, `World::player_push` | `script/acting.rs`, `actors/mod.rs`, `script/world.rs` | Characters the player walks into give way; the `pushable` command sets the flag (kept in saves) (since `7eb72a5`) |
| `World::chain_nodes` | `script/world.rs` | Nodes linked by `target` from a first node (`pub(super)` since `578ec73`) |
| `World::fades`, `TRANSPORT_TIME` | `script/world.rs` | What is part see-through, for drawing; transport fade time |
| `World::hurt`, `hurt_at`, `body_colliders`, `walker_near` | `script/acting.rs` | Harm, bodies for collision, door sensing |
| `World::died` | `script/world.rs` | Death and group death threads |
| `World::aim_point` | `script/acting.rs` | Nearest live enemy or target in sight, for `ARENAVM_AIM` |
| `World::create_cinematic`, `read_cinematic`, `begin_cinematic`, `end_cinematic`, `CinRun` | `script/acting.rs` | Cinematics; `read_cinematic` reads a `.cin` again for an object restored from a save (since `9060cfa`) |
| `FALL_SPEED` (600) | `script/acting.rs` | How fast a character left in the air falls (**assumed**, since `38f7dc8`) |
| `Brain`, `Layer`, `Library`, `think`, `state_map`, `fire` | `script/brain.rs` | State-machine runner; `fire` waits for `weapon_ready`, aims with the hold's spread, tests each pellet against `TARGET_BOX` and shows the shot with `fx::weapon_fire` (since `5940b9d`); `think` does nothing while `World::ai_held` |
| `Hold`, `Hold::read`, `Volley`, `Phase`, `Context::volley` | `script/brain.rs` | The gameplay database's `Hold<archetype>` and the `torsoAimAndFireWeapon` volley it drives (since `5940b9d`) |
| `VolleyArgs`, `first_phase`, `aim_check`, `Aimed` | `script/brain.rs` | The volley's four arguments, where it starts and when aiming ends (since `7a16948`) |
| `Actor::flags`, `flag_command`, `set_flag`, `flag`, `type_name`, `cone_distance`; `FLAG_ALIASES`, `CONE_DISTANCE` (128) | `actors/mod.rs` | Named actor flags and the cone distance (since `eaeb098`) |
| `Brain::other_died`, `World::tell_others_of_death` | `script/brain.rs`, `script/world.rs` | `OTHER_DIED` (since `eaeb098`) |
| `Context::cone_of_fire`, `in_cone`, `CONE_YAW` (5), `PLAYER_CONE_DISTANCE` (128) | `script/brain.rs` | `IN_CONE_OF_FIRE`, `IN_PLAYER_CONE_OF_FIRE` (since `eaeb098`) |
| `make_player_stand_in`, `remove_player_stand_in`, `change_body` (the model before a script sets one: `games::ef2::PLAYER_STAND_IN_MODEL`, through `Rules::stand_in_model`) | `script/acting.rs` | `fakeplayer`, `removefakeplayer`, `model` on a character (since `2fc2c6c`) |
| `Actor::drawn_bounds` | `actors/mod.rs` | The box round what a model draws now, for the drive's `aim` (since `3d8aa2a`) |
| `TARGET_BOX` (32 × 92) | `script/brain.rs` | The box a character's bullet must meet (**assumed**, `5940b9d`) |
| `Weapon` (`archetype`, `bullets`, `refire`, `hold`), `weapon_info`, `read_weapon` (private) | `script/acting.rs` | An actor weapon as its definition and hold give it; `accuracy` removed in `5940b9d` |
| `Context::group_attack`, `node_id`, `Brain::told_enemy` | `script/brain.rs` | `groupattack`; the character's `setnodeid`; an enemy its group gave it (since `574e002`) |
| `World::ai_held`; `level_ai` in `commands/characters.rs` | `script/world.rs`, `script/commands/characters.rs` | Every character's AI held by `level_ai(0)` until `level_ai(1)` (since `2d3e1ae`) |
| `Brain::stage`, `getstage` | `script/brain.rs`, `script/acting.rs` | The state machine's stage; the script command that reads it (since `9a95dae`) |
| `snipeenemy` in `Context` (torso behaviour) | `script/brain.rs` | Face the enemy, then one shot (since `9a95dae`; arguments **assumed**) |
| `Context::sees`, `in_view`, `line_clear`, `in_field`, `Brain::sight` | `script/brain.rs` | Sight: range, field of view (the character's `fov`, else `FOV` 150), a line to the middle (`TARGET_MIDDLE` 40) or top (`TARGET_TOP` 76, both **assumed**), kept `SIGHT_RECHECK` (0.2 to 0.3 s) (since `2fc2c6c`); traced with `shot_sweep` since `3b6cc31` |
| `PERSONAL_SPACE`, `crowds` | `script/acting.rs` | A character's own walk stops 40 units from the player (since `83c54d7`; **assumed**) |
| `NodeWork`, `Context::work_at_node`, `Context::extend_patrol`, `Node::wait`, `wait_for_anim`, `entry_thread`, `exit_thread` | `script/brain.rs`, `actors/nav.rs` | Work clips and unbroken patrols (since `9c18211`); when work ends and the node's threads (since `aa96a4e`; `WORK_TIME` removed) |
| `pushed_by_triggers`, `Actor::thrown` | `script/acting.rs`, `actors/mod.rs` | Characters thrown or blown by push triggers (since `5e4bff7`) |
| `Track::repeat`, `end_clip_loop`, `World::clip_loops` | `actors/mod.rs`, `script/acting.rs`, `script/world.rs` | A clip handing on to itself loops; a clip's `loopsound` lasts while the clip does; late frame events fire at the clip's end (since `6eead51`; [clip sounds](../features/clip-sounds.md)) |
| `Brain::behavior_name` | `script/brain.rs` | The running behaviour for `ARENAVM_TRACE_ACTORS` (since `37f91fa`) |

## API Reference

```rust
// script/acting.rs
pub fn place_cast(world: &mut World, assets: &mut Assets, map: &Bsp);
pub fn command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply>;
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32);
pub fn report(world: &World, near: Vec3) -> Vec<String>;
pub fn spawn_from(world: &mut World, assets: &mut Assets, spawner: usize) -> Option<usize>;
pub fn spawned(world: &mut World, assets: &mut Assets, id: usize);   // a script's spawn: a body or show_prop
pub fn show_prop(world: &mut World, id: usize);                       // since 09d4e3d
pub fn tick_player_body(world: &mut World, assets: &mut Assets, show: bool, yaw: f32, moving: bool);
impl World {
    pub fn hurt(&mut self, target: usize, amount: f32, from: Option<usize>);
}
// script/world.rs
impl World {
    pub fn died(&mut self, id: usize);
    pub fn fades(&self) -> Vec<(usize, f32)>;              // (renderer id, opacity), sorted by id
    pub(super) fn chain_nodes(&self, first: usize) -> Vec<PathNode>;
}
// actors/mod.rs
impl Actor {
    pub fn play(&mut self, assets: &mut Assets, name: &str, looping: bool) -> bool;   // false: no such clip
    pub fn advance(&mut self, dt: f32) -> Vec<ClipEvent>;   // pending exit events first
    pub fn morph(&mut self, name: &str, amount: Option<f32>);
    pub fn speak(&mut self, lip: Option<Lip>);
    pub fn face_report(&self) -> String;
    pub fn shape_report(&self) -> Vec<String>;   // ARENAVM_TRACE_SHAPES (c07ec7f)
}
pub fn parse_lip(text: &str) -> Lip;
// actors/rig.rs
impl Morphs {
    pub fn parse(data: &[u8]) -> Result<Self>;
}
pub enum When { First, Entry, Last, Exit, Every, Frame(u32) }
pub type Block = Rc<Vec<Vec<String>>>;
pub struct ClipEvent { pub when: When, pub command: String, pub args: Vec<String>, pub block: Option<Block> }
pub struct EmitterDef { pub kind: String, pub args: Vec<String>, pub block: Block }
pub fn sections(text: &str) -> Sections;
// script/brain.rs
pub struct Brain { /* … */ pub stage: i32, /* … */ }   // getstage answers it (9a95dae)
// think returns at once while World::ai_held (level_ai(0), 2d3e1ae)
pub fn think(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor);
// One shot of the actor's weapon at target; false while the weapon's shoot clip still runs (5940b9d)
pub fn fire(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor,
            target: Option<usize>) -> bool;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hold {
    pub aim: String, pub aim_time: (f32, f32), pub prefire: String, pub fire: String,
    pub fire_time: (f32, f32), pub postfire: String, pub shots: u32,    // times: -1 for none
    pub spread: Vec2, pub initial_spread: f32, pub spread_multiplier: f32,
}
impl Hold {
    pub fn read(gameplay: &Gameplay, weapon: &Weapon) -> Self;   // Hold<archetype>, else <name>_fire once
}
// script/acting.rs
pub struct Weapon { pub name: String, pub damage: f32, pub range: f32, pub sound: String,
                    pub projectile: String, pub archetype: String, pub bullets: u32,
                    pub refire: f32, pub hold: Hold }
pub fn weapon_info(world: &mut World, assets: &mut Assets, actor: &Actor) -> Option<Rc<Weapon>>;
// actors/mod.rs
pub struct Actor { /* … */ pub pushable: bool,   // true by default (7eb72a5)
                   pub weapon_ready: f32, pub shots: u32, pub spread_now: Option<f32>, /* … */ }
// script/acting.rs (7eb72a5)
fn push_aside(world: &mut World, solid: Option<&Solid>, dt: f32);   // from tick_all, after the characters
// actors/nav.rs
pub struct Node { /* … */ pub priority: i32 }   // `priority`; lowest taken first (be65fb2)
impl Nav {
    pub fn from_entities(entities: &[BTreeMap<String, String>]) -> Self;
    pub fn route(&mut self, solid: &Solid, from: Vec3, to: Vec3) -> Option<VecDeque<Vec3>>;
    pub fn lift_node(&mut self, volume: &str, who: usize) -> Option<usize>;   // volume: lower-case name; held for `who`
    // node_id 0: any node; else only nodes with that nodeid or none (574e002)
    pub fn helper(&self, p: Vec3, range: f32, kind: u32, work: bool, who: usize, node_id: i32) -> Option<usize>;
}
// script/world.rs
impl World {
    pub fn call_volume_for(&self, who: usize) -> Option<usize>;   // PLAYER_IN_CALL_VOLUME (be65fb2)
    fn carry_riders(&mut self, previous: &[Vec3]);                // from World::tick (3947729)
}
```

`acting::command` returns `None` when the entity has no actor or the command isn't a character
command, so the general handling in `world::Binding` applies.

## Debugging

| Symptom | Check |
|---|---|
| What are the characters in a level doing? | `ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` prints `acting::report` every 5 s for 90 s. In the real loop, since `37f91fa`, `ARENAVM_TRACE_ACTORS=<seconds>` prints it (with the running behaviour) for characters within 2000 units of the player, and `ARENAVM_TRACE_STATES=<targetname\|all>` each state a machine enters ([trace hooks](../features/trace-hooks.md)). |
| A character walks on the spot, or a drone hitches | Since `83c54d7` and `9c18211` held-up walkers rest and patrols don't pause; `ARENAVM_TRACE_STATES` shows a machine re-entering states every think (as `Work` did). |
| A teammate ends up inside the player | Since `83c54d7` characters' own walks stop 40 units off; one a script walks in can still overlap, and the player can then walk away from it ([character clips and bodies](../features/character-clips.md)). |
| Counts across all levels | `--arena-script-check` prints characters, those with state machines, those fighting at the end, and levels that played a cinematic. |
| A teammate blocks a doorway | Is it `pushable` and not `actor_type` `enemy`? It gives way only while the player walks into it within 34 units across ([pushing characters aside](../features/pushing-characters.md)). |
| A creature hangs in mid-air | Since `38f7dc8` it falls to a floor below if its AI is on and nothing holds it; one bound, walking, moved by a script, hidden, dead, with AI off or with no floor within 4096 units below stays ([characters left in the air](../features/falling-characters.md)) |
| A character stands still | Its behaviour may have no stand-in, or a condition is about something not implemented (false). AI off (`ai_off`) or a script clip (`scripted_until`) also hold it. |
| A fight goes wrong | `--arena-fight-check <map>` fires a real weapon at each live enemy in turn, from four sides, and prints shots, hits, deaths and any level change. |
| A fight never ends | The death threads: `killthread`, `setgroupid`, `groupdeaththread` keys in the F8 dump. A spawned wave missing: does the spawner have a `modelname`? (`spawnnow` returns `NULL` without one, or when the model is neither skeletal nor an item.) |
| A scene stalls on a character turning | Since `425d449` a `turntoangle` past 180 finishes. `ARENAVM_TRACE=<map> --arena-script-check` shows the character's state every 5 s. |
| A spawned item can't be seen | Since `09d4e3d` models with no skeleton made in play are drawn; see [rendering](rendering.md#models-made-in-play). Before, they could be picked up and scanned but not seen. |
| Characters fire too much or too little | `ARENAVM_TRACE_WEAPON=1` prints `npc shot <time> <id> <name> <weapon>` for each shot (since `5940b9d`). Check the weapon definition's `archetype` names a `Hold` object in `gameplay.gdb`; with none, the fire clip plays once a volley. A weapon fires no faster than its `shoot` clip runs. |
| Only one of a group fights | `groupattack` in its state machine tells the rest of its `setgroupid` group (since `574e002`); the F8 dump's `setgroupid` keys must match. |
| A character never goes to its post, or goes to another's | Its `setnodeid` limits it to helper nodes with that `nodeid` or none (since `574e002`); compare the keys in the F8 dump. |
| A sniper never fires | `SnipeEnemy` runs since `9a95dae`: it needs the enemy in sight for its whole aim time, and fails when the enemy is hidden. |
| A boss's stage scene picks the wrong part | `getstage` answers `Brain::stage` since `9a95dae`; the stage moves only on `gotonextstage` and `gotostage` in its state machine. |
| Characters don't follow a path | Since `578ec73` `followpath` and `blindlyfollowpath` walk characters along node chains. Does the path name an entity? (`missing_targets` in `--arena-script-check`.) `ARENAVM_TRACE_FACE=<name>` prints the character's origin every frame. |
| Enemies stand still at a level's start, then all act at once | A script's `level_ai(0)` holds every character until `level_ai(1)` (since `2d3e1ae`); a holodeck lesson holds them while its grid fades. A script that never says `level_ai(1)` leaves them held. |
| A face snarls or gapes, or keeps an expression after a line | Since `c07ec7f` a line's expressions end at the next whole one, `MORPH_Base`/`exp_Base` or the line's end. The face trace after the line should show no shapes left but blinks and what scripts set; shapes a script's `morph` set stay until `unmorph`. |
| A shape looks wrong | Pin it alone: `ARENAVM_MORPH="<shape> 1" ARENAVM_LOOK=<name> ARENAVM_FOV=5 --capture out.png`; `ARENAVM_TRACE_SHAPES=1` with the face trace reports its vertices, moves and bones (`=vertices` for every vertex). The common `c-t` shape lifting the lips is the original's own animation. |
| A mouth doesn't move | `ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> --arena-script-check`: `shapes in rig 0` means its morph files didn't load; `lip -` means the line had no `.lip`. For a look, `ARENAVM_LOOK=<name> ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=400` with `--capture`. |
| A character pops in or out | A fade should blend (since `1473278`); below 0.05 opacity it is not drawn. Opacity isn't in the dump; capture the moment with `ARENAVM_LOOK=<name> ARENAVM_CAPTURE_EVERY=60 --capture`. |
| In the game | The F8 dump lists every character with its state, and since `3947729` its position and mesh height (`at x y z, mesh z lo to hi`). |
| A teammate is left behind by a lift, or floats beside it | Since `3947729` characters standing on what moved are carried; since `c8c725d` collision is rebuilt before they walk. A drive's `report 30` every few seconds shows their z against the player's. |
| A lift won't go | Its call volume waits for everyone its `requiredentity` names (since `be65fb2`); the dump's trigger line ends `, needs <names>`. Are they walking to its helper nodes (`GotoLiftPosition`)? |
| A teammate blocks a doorway or a lift's exit | `IN_THE_WAY` needs the player within 96 units, facing it within 60 degrees; `MoveFromConeOfFire` fails where no side is clear. |
| Effects on clips missing | Since `b03b4dd` effect events (`tagspawn`, `originspawn`, `tagbeamspawn`, `tagtraceimpactspawn`, `emitteron`) go to `fx::clip_event` for every model on a skeleton, characters and props as well as weapons (`ARENAVM.md` says so since `e26a6f3`). Attached models, render effects, dynamic lights and swipes aren't run, and vertex-animated props run no clip events (known gaps). |
| A character dies too easily, or never | Its health comes from its archetype in `gameplay.gdb`, then the definition, then 100; a map key or script `health` overrides. `ARENAVM_TRACE=<map> --arena-script-check` reports each character's health. |
| The player's body is missing in a fixed-camera level | `World::played_through_camera` must be true (no cinematic, freeze or letterbox), and `World::player_model` must name a model that loads. |
| A sound repeats on a looping clip | `entry` goes off once, `first` each cycle: check which the definition uses. |
| An `exit` event never fires | It goes off when the clip is replaced or ends; `Actor::pending` holds it until the next `advance`. |
