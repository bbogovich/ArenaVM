# Collision and movement

How the player stands, walks, climbs and lands. Both modules are Looking Glass's (written for
Alice), made profile-aware so EF2's body, speeds, crouch, ladders and falling damage use the same
code. Plan phase: [4 Walk](../implementation-plan/phase-4-walk.md), with ladders, crouch and
falling damage added in [7 Game](../implementation-plan/phase-7-game.md). Files:

| File | Role |
|---|---|
| `src/collision.rs` | Continuous box sweeps against convex brush hulls and patch facets, plus dynamic colliders (doors, script-moved entities, characters); since `3b6cc31` a shot's sweep that passes clip brushes |
| `src/movement.rs` | The player body: fixed 120 Hz steps, ground detection, stepping, sliding, jumping, swimming, ladders, landing speed |

**Items.** Realizes A-GEN-004; ledge catching is Alice's alone (R-ALICE-001 C3).

**Known debt.** The hull builder is copied (#23).

## Architecture Overview

`collision::World::from_bsp` builds a static tree of hulls from the map's solid brushes and
tessellated patches. Each frame the game loop adds what moves:

| Layer | Set by | Contents |
|---|---|---|
| Static | `World::from_bsp` | World brushes whose contents match the player's mask (solid, or player clip) and patch facets; since `3b6cc31` each hull is marked clip only when its brush isn't solid (`clip_only`) |
| Dynamic | `set_dynamic` (from `apply_collision` in the game loop) | Door hulls (`Movers::colliders`) and solid script entities (`script::world::World::colliders`): inline models, solid props |
| Bodies | `set_bodies` | Characters near the player (`World::body_colliders`) |
| Body height | `set_body_height` | The player's current height: `profile.body` or `profile.crouched_body` |

The player is an axis-aligned box: 30 by 30 across (`PLAYER_HALF` x and y = 15), with its height
from the profile through `body_height`. `room_for(feet, height)` asks whether a body of that height
fits, which is how crouch decides when standing up is allowed.

### Data flow

```mermaid
flowchart LR
    B["Bsp brushes, patches"] --> W["collision::World::from_bsp"]
    MV["Movers::colliders (doors)"] --> D["set_dynamic"]
    SW["script World::colliders<br/>(inline models, solid props)"] --> D
    D --> W
    BC["World::body_colliders<br/>(nearby characters)"] --> SB["set_bodies"] --> W
    PR["Profile body / crouched_body"] --> BH["set_body_height"] --> W
    W --> T["sweep / body_trace / room_for"]
    T --> P["movement::Player::tick"]
    C["Controls: wish, jump, run, use, swim, rise"] --> P
    P --> O["feet, velocity, grounded,<br/>landings, landing_speed"]
```

### Logic flow: one fixed step

```mermaid
flowchart TD
    A["FixedClock::advance(dt)<br/>steps of 1/120 s"] --> B["Player::tick"]
    B --> C{"swimming?"}
    C -->|yes| SW["swim (immersion)"]
    C -->|no| D["target speed = wish × run_speed or walk_speed"]
    D --> E{"on a ladder and airborne?"}
    E -->|yes| F["horizontal = target (no drift)"]
    E -->|no| G["accelerate: 1800 ground, 420 air"]
    F & G --> H{"jump and grounded?"}
    H -->|yes| I["vz = jump_speed (+ crouch_jump if crouched)"]
    H -->|no| J{"ladder speed set?"}
    J -->|yes| K["vz = climb speed (0 holds)"]
    J -->|no| L["follow the ground plane"]
    I & K & L --> M["gravity (a level's, else GRAVITY)<br/>unless held on a ladder"]
    M --> N["slide; try each of the profile's steps up (18; EF2 33, then 16.5)"]
    N --> O["ground test: normal.z ≥ 0.65"]
    O --> P{"just landed?"}
    P -->|yes| Q["landings += 1<br/>landing_speed = downward speed<br/>(halved in water)"]
```

The game loop, not `movement.rs`, turns `landings` and `landing_speed` into damage using the
profile's `hard_landing` table ([falling damage](../features/falling-damage.md)), and decides
when the player is on a ladder ([ladders](../features/ladders.md)).

Since `ee84af6` the fall uses `Player::gravity` when set, else `GRAVITY` (800). The game loop sets
it each frame from the world's gravity, which a level's `physicsvar("gravity", n)` gives
(`m3l1a`'s low gravity); it isn't serialised with the player. Only the player's fall changes
([level gravity](../features/gravity.md)).

### Driven movement and footing

Since `425d449` the game loop adds a drive's controls (`ARENAVM_DRIVE`,
[drive routes](../features/drive-routes.md)) to the player's own before building `Controls`: its
walk direction to the wished movement, its crouch and jump to the bindings', its yaw and pitch to
the camera. The ladder push is the forward keys, the stick and the drive's walk direction along
the view, so a driven player climbs ladders as one holding forward does. A `tp` step sets
`Player::feet` and zeroes `velocity`.

Each frame the loop also copies `Player::grounded` into the script world
(`World::player_grounded`; false while flying), which answers `isplayeronground`; the headless
checks, with no body, keep it true.

`--arena-floor-map` (`script::floor_map`) sweeps a small box (8 by 8 by 1 half-extents) down from
a height over a grid with the same `collision::World`, doors and solid script entities included,
to print floor heights for planning a route. Clip brushes are in that collision, so they show in
the floor map as floor or `#` though nothing is drawn there.

### Placed models' solidity

`acting::place_cast` gives a placed vertex-animated model a solid box round its resting mesh
(`models::vertex_bounds`, turned and scaled as placed; since `aa96a4e` shifted by the
definition's `origin` offset, so the box sits where the model is drawn), which `World::colliders` hands to the
dynamic layer; the definition's own `setsize` isn't used, as it doesn't match the mesh. A box
thinner than 4 units or longer than 512 is dropped, and `ARENAVM_PROPS` prints each box made. A placed model gets no box when it is an
item, when the map merged it into the world (`baked_into_map`), when its entity has a `notsolid`
key or, since `df6b579`, when its definition's server init says `ghost` or `notsolid`
(`acting::ghost_model`, read once per path). Most of those are effect emitters. Before
`df6b579` they were solid: in `m1l1a` the spark emitters round a plasma conduit's hole stood as
boxes in the crawl-through the player needs to reach a power coupling, so the way on stayed shut
([models](models.md#solidity-from-the-definition)).

```mermaid
flowchart TD
    E["placed entity with a TIKI"] --> I{"item, baked into the map,<br/>or notsolid key?"}
    I -->|yes| N["no prop box"]
    I -->|no| G{"definition's server init:<br/>ghost or notsolid? (df6b579)"}
    G -->|yes| N
    G -->|no| B["box round the resting mesh<br/>(vertex_bounds)"]
    B --> C["World::colliders → set_dynamic"]
```

### Fixtures

Since issue #50. A game whose maps say in an entity's keys which models stand in the way, break or
are used gives `Rules::fixtures`, which turns those keys into a `Fixture`
(`src/arena/script/fixtures.rs`); the first Elite Force does (`src/games/ef1/fixtures.rs`). Its box
goes the way of any other solid entity's, through `World::colliders`, and doesn't turn with the model.

| What happens | What a fixture does |
| --- | --- |
| A body meets it | Stops, if it is `solid` |
| A shot meets it | Stops, if it is `solid` or can still be harmed |
| Harm (`World::hurt_at`) | Takes from its health; at none, it breaks |
| Use (`World::fire`, or by hand through `fixture_at_hand`) | As `Use` says: sets its targets off like any entity, breaks it, turns it to its used version and back, or nothing |
| It breaks, once | Its targets go off, its blast and sound follow, and it shows its broken version or goes; it stops being solid unless `stays_solid` |

`Ent::version` says which version shows, and `Version::drawn_as` gives the renderer's id of it. A
saved game keeps the version with the entity's health and solidity; one written before this has
every fixture whole. What a level's scripts do besides, on harm and on breaking, the game's own
script machine reads from `Stage::harmed`.

A fixture with a `turret` (`src/arena/script/turrets.rs`, since issue #66) also aims and fires: use
switches it on and off (`Use::Switches`), and each tick it notices the enemy nearest it that it has a
clear line to, with the sides fighters use, turns its arm and head within their swing and puts its
shots among the weapons' projectiles. Its arm and head are drawn as parts of their own, moved as
`World::transforms` gives; broken, they are gone. A save keeps whether it is on and where it looks.
What the first Elite Force's turrets are is in `src/games/ef1/turrets.rs`.

Since issue #67 a fixture may also carry a `Wreck` (`src/arena/script/fx/wreck.rs`): the sound it is
heard with and what it throws, each a `Scatter` of models or sprites with a count, speed, gravity,
bounce, life and size. Breaking queues it on `World`, and the next tick makes particles of it: they are
drawn and capped with the other effects, stop nothing, and go after their life. What each game's things
give off is the game's to say (`src/games/ef1/wreck.rs`).

### Where a player can shoot from

`--arena-sight-check "map x y z radius [hx hy hz] [cell]"` (`script::sight_check`, since
`df6b579`) lists every place within `radius` (512 by default) of a point where the player can
stand or crouch with a clear shot at it, nearest first. It loads the map with no window, runs its
script for 5 s, builds the collision with the doors and solid script entities, then walks a grid
of `cell` units (16 by default, at least 4). In each column it finds every floor from the top
down: a crouched body that fits, swept down to ground whose normal's z is over 0.7. At each floor
the eye is at the profile's standing eye height if a standing body fits there, else at the
crouched one. A floor counts when its eye is within `radius` of the point and a
`shot_sweep` from the eye reaches the point, or one of eight aim points at 0.8 of the box's half
size (`hx hy hz`, none by default) toward its corners: a shot that ends within 8 units of the box
reaches it, so a model inside the box doesn't hide it. Characters aren't in the collision.

It prints `<n> of <floors> places to stand have a clear shot at <point> within <radius>`, then up
to 40 places (`ARENAVM_SIGHT_LIST` sets how many) as `x y z  <distance> away`, with `, crouched`
where only a crouched body fits. An empty list for a target that must be shot means the way to it
is not a place to stand in sight: in `m1l1a` it showed power coupling 1's shaft closed to every
standing place outside, and the crawlway was found instead
([workflows](../workflows/index.md#finding-where-a-player-can-shoot-a-target-from)).

### Turned inline models

Until `9b80be6` a moving inline model (a door, a lift cab) collided only moved: its collider was
the map's shape translated (`Collider::translated`). `m2l1`'s lecture hall cab turns 180 degrees
on its pivot between stops, so its back wall, drawn turned, still collided where it started,
across the doorway. `Collider::placed(pivot, origin, rotation)` now gives the shape turned about
`pivot` and moved so `pivot` lands on `origin`. Each convex hull is turned as it is: a turned
plane still bounds a turned convex hull, so each plane's normal is turned and its distance
moved, with no need to rebuild the hull from its corners; the hull's box is the box round its
turned corners, a little loose. With no turn it is the plain translation. The script world uses
it only for entities bound to something that turns, caching the turned shape per rotation
(`Ent::placed`; [level scripts](../architecture/level-scripts.md#bound-entities-and-turning-lift-cabs)),
as turning shapes every frame for spinning props would be too slow. Since `38f7dc8` it also turns
an unbound entity with a brush model that a script has turned (`m4l1a`'s fallen braces,
`rotateZdown`): a brush starts unturned, so its whole turn is the script's
([scripted turns](../features/scripted-turns.md)). Other unbound things keep their shape as made.

A character in the air uses the same collision: since `38f7dc8` one with its AI on, not held by
a script and with a floor within 4096 units below sweeps its body box down at 600 units a second
(**assumed**) until `actor_footing` finds it standing
([characters left in the air](../features/falling-characters.md)).

### Shots and clip brushes

The player's collision world holds clip brushes as well as solid ones: brushes that stop bodies
but have no solid contents, such as a moveclip pillar in front of something the player must
shoot. Before `3b6cc31` shots were traced with `sweep` against that same world, so a clip stopped
them: in `m1l1a` the phaser never reached a power coupling behind one, and the way on stayed
shut.

Since `3b6cc31`, `World::from_bsp_mask` records, for each static hull, whether its brush's
contents lack the solid bit (`clip_only`; patch facets are never clip only), and
`World::shot_sweep` is `sweep` with those hulls left out, as the Quake 3 family's shot mask leaves
clips out (**inferred** for EF2: the original's masks are in its code). Dynamic colliders (doors,
inline models, solid script entities) and bodies are swept as before, so an inline model's clip
brushes, such as a forcefield's, still stop a shot. Movement is unchanged: bodies are still swept with
`sweep`.

| Trace | Caller | Sweep |
|---|---|---|
| The player's hitscan shots | `arsenal::trace` | `shot_sweep` |
| The face a projectile hit | `arsenal::tick_flying` | `shot_sweep` |
| The tricorder scan's first wall | `arsenal::scan_target` | `shot_sweep` |
| A beam effect's end | `fx::shot_end` | `shot_sweep` |
| A character's sight of another | `brain::Context::sees` | `shot_sweep` |
| A character's shot | `brain::fire` | `shot_sweep` |
| The player's body, ledges, the floor map | `movement.rs`, `floor_map` | `sweep`, `body_trace`, `ledge_trace` |
| The sight check's floors; its shots | `sight_check` | `body_clear`, `body_trace`; `shot_sweep` (since `df6b579`) |

```mermaid
flowchart LR
    B["map brush"] --> M{"contents & mask"}
    M -->|"solid bit set"| H["hull, clip_only false"]
    M -->|"clip, not solid"| C["hull, clip_only true"]
    H & C --> SW["sweep: bodies, movement"]
    H --> SS["shot_sweep: shots, beams,<br/>scan, sight"]
    D["dynamic colliders and bodies<br/>(doors, inline models)"] --> SW
    D --> SS
```

### Player clips, monster clips and bodies

Since `5e4bff7` the player and characters are stopped by different clips, as in the Quake 3
family ([character clips and bodies](../features/character-clips.md)). For games other than
Alice, `World::from_bsp_mask` keeps monster clips (`MONSTER_CLIP`, 0x20000) as well as the player
mask, and records each hull's bits (`blocks`). `passes` holds the clip bit that lets a body
through now: `MONSTER_CLIP` for the player (the default), `PLAYER_CLIP` (0x10000) while
`for_characters(true)` is on, which `acting::tick_all` sets around the characters' moves. Since
`9c18211` an inline model built only of player clip (`Collider::player_clip_only`) is skipped
while characters move, as the world's player clips are. `moveclip` and `clipall` stop both.

| Mover | Player clip | Monster clip | Before `5e4bff7` |
|---|---|---|---|
| The player | Stops | Passes | Same |
| Characters | Pass (inline models too, since `9c18211`) | Stop | Player clips stopped them; monster clips didn't |

Two more changes to the sweep, both from driving `m4l1a`:

- **Bodies the player is inside** (`cb55b46`, `31d1730`). In `sweep_geometry`, a character's
  body collider whose trace starts solid is skipped when the move ends no nearer the body's
  middle (in the floor plane) than it started, so the player can walk away from a character a
  script sent into them, but not further in.
- **Rounding on tilted faces** (`5e4bff7`). The hull clip lets a start exactly on a face through
  when the move stays outside the face and approaches it by under 0.001, as well as when it moves
  along or away from it; before, such a move on `m4l1a`'s slightly tilted grate was clipped at
  fraction 0 with a floor normal, and the player stopped dead.

### Two faces that nearly agree

`slide` moves the body up to five times a tick, and turns the move along every face met so far (`constrain`). A face
whose normal agrees with a listed one to 0.9999 (0.8 degrees) is a repeat and isn't listed again, unless the move still goes
into it by over 0.001 units a second. Before issue #85 it never was: between two faces of a curve half a degree apart the
move was turned along the first, went into the second by 1.3 units a second, and all five tries ended where they began.
With the same push the next tick did the same, so a player on `ent-training1`'s ladder down hung in mid-air
([ladders](../features/ladders.md)).

### A round body at a curve's edge

A hull is its own planes plus the axis and edge planes that make a box's sweep exact (Quake 3's bevels). `Size::reach`
moves each plane out by what the body reaches along it. For a round body (`Profile::round_body`, Elite Force II only)
that is right at a face and too much at a corner: planes moved out 22 meet up to 31 from a square corner. Beside a pipe
in `m1l1c` the flat end of one length and the face of the bend before it met that way, and a player who touched neither
could go nowhere (issue #37, R-EF2-004).

So when a sweep of a round body meets a piece of a curve, `clip_hull` asks `Hull::past_corner` whether the body is
there further than its radius from the piece's outline, as seen from above. If it is, the plane that touches the outline's nearest
point, facing the body, joins the hull's own and the sweep is made again, up to eight times. The hull lies wholly
behind such a plane, so it never lets a body in. Up and down nothing changes: a step's top is met as before. Only
`curve_hull` keeps a hull's `corners`, which is what asks for this. A body that starts behind a one-sided curve
isn't tested against its edges this way, so it still comes out past them.

Brushes, terrain and models keep their planes as they are. Rounding brushes too was tried and dropped: in `m7l2b` the
body then fits 19 units further into a notch between two brushes under the broken floor, and most drops through it
ended on a ledge at z 0 or 32 instead of the bottom at -256, with the recorded route stuck above.

Box bodies (Alice, the first Elite Force, characters) take none of this.

## What a game declares for collision

`Rules::collision` is a `&'static collision::Rules` (`src/collision.rs`). `Rules::NONE`, all false, is
what Elite Force II and the Quake 3 family declare; Alice declares all of them (`COLLISION` in
`src/games/alice/mod.rs`), which gives her the collision she had before the fork (issue #31).

| Field | When declared (Alice) | Otherwise |
|---|---|---|
| `curves_two_sided` | A curved patch stops a box from both sides | Only at its front (`e51a524`) |
| `flagged_curves_open` | A curve whose material is flagged nonsolid stops nothing | Its contents alone decide |
| `grazing_stops` | A move that turns towards a touched face at all is stopped | Under 0.001 passes along the face (`5e4bff7`) |
| `no_monster_clips` | The world leaves out monster clips | They are kept for characters |
| `rope_class` | The entity classname that is a rope (`func_rope`) | No ropes |
| `accelerator_class` | The trigger classname that boosts a moving player (`trigger_accelerate`) | No boosters; `trigger_push` works for every game |

The rules are read once, when a `World` or `Collider` is built; the allowance for grazing is kept in it as
a number, so a trace asks the game nothing. Alice's recorded routes repeat her moves to the last bit,
so even the 0.001 made seven of the route checks fail. `World::from_bsp_by` takes the rules as an argument, for tests.

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| The player's body is round, 22 units to every side, 96 tall and 49 crouched | [the player's body](../features/player-body.md) |
| What stops whom: props, curves (front only, unless the game [declares otherwise](#what-a-game-declares-for-collision)), clips | [solidity](../features/solidity.md) |
| Platforms that tip and sink (`script/platforms.rs`) | [platforms](../features/platforms.md) |
| Gravity paths pull the player along (`traversal/current.rs`) | [gravity paths](../features/gravity-paths.md) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `World` | `collision.rs` | Static tree plus dynamic layers |
| `World::from_bsp`, `actor_world` | `collision.rs` | Build from a map (`actor_world` for characters) |
| `World::sweep`, `sweep_except`, `body_trace`, `body_clear` | `collision.rs` | Box traces |
| `World::shot_sweep` | `collision.rs` | A box trace that passes clip hulls with no solid contents: shots, beams, the scan, sight (since `3b6cc31`) |
| `World::clip_only` (private) | `collision.rs` | Per static hull: a clip brush that isn't solid (since `3b6cc31`) |
| `World::set_dynamic`, `set_bodies`, `set_body_height`, `crouched`, `room_for` | `collision.rs` | Per-frame layers and the body |
| `Collider` | `collision.rs` | One movable shape: `model`, `triangles`, `box_bounds`, `translated`, `contains`, `touches`, `rider_feet` |
| `Collider::placed`, `Hull::turned` (private) | `collision.rs` | A movable shape turned about a pivot and moved; one hull's planes and box turned (since `9b80be6`) |
| `Hull::past_corner`, `outline`, `meet_hull`, `clip_hull` (private) | `collision.rs` | One hull against one sweep; a round body measured from a curve piece's corners (since issue #37) |
| `Trace` | `collision.rs` | Fraction, end, normal, start/all solid |
| `PLAYER_HALF`, `PLAYER_CENTER`, `SKIN` | `collision.rs` | Body box constants (Alice's 56-unit body; EF2 overrides the height) |
| `Player` | `movement.rs` | Feet, velocity, grounded, `ladder: Option<f32>`, `landings`, `landing_speed`, swimming; `gravity: Option<f32>` (`#[serde(skip)]`, since `ee84af6`) |
| `Player::tick`, `Player::spawn`, `Player::new` | `movement.rs` | Step the body; place it |
| `Controls` | `movement.rs` | `wish`, `jump`, `run`, `use_pressed`, `swim`, `rise` |
| `FixedClock` | `movement.rs` | Runs `tick` at `FIXED_DT` = 1/120 s regardless of frame rate |
| `STEP_HEIGHT` (18), `GROUND_Z` (0.65), `GRAVITY` (800) | `movement.rs` | Movement constants; `GRAVITY` unless `Player::gravity` is set |
| `drive::Controls`, `drive::Seen` | `src/arena/drive.rs` | What a drive asks of the controls each frame; what it sees (since `425d449`) |
| `script::World::player_grounded` | `src/arena/script/world.rs` | The player's footing for `isplayeronground` (since `425d449`) |
| `script::floor_map` | `src/arena/script/mod.rs` | `--arena-floor-map` (since `425d449`) |
| `script::sight_check` | `src/arena/script/mod.rs` | `--arena-sight-check`: places to stand or crouch with a clear shot at a point (since `df6b579`) |
| `PLAYER_CLIP`, `MONSTER_CLIP`, `World::blocks`, `World::passes`, `World::for_characters` | `src/collision.rs` | Which clips stop the player and which stop characters (since `5e4bff7`) |
| `Collider::player_clip_only` | `src/collision.rs` | An inline model of player clip only, passed by characters (since `9c18211`) |
| `World::sweep_geometry` | `src/collision.rs` | Skips a body the player is inside for moves away from it (since `cb55b46`, `31d1730`) |
| `acting::place_cast`, `acting::ghost_model` (private) | `src/arena/script/acting.rs` | Placed models' prop boxes; a definition that is `ghost` or `notsolid` gets none (since `df6b579`) |

## API Reference

```rust
// collision.rs
impl World {
    pub fn from_bsp(map: &Bsp) -> Result<Self>;
    pub fn sweep(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace;
    pub fn shot_sweep(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace;   // clips that aren't solid let it through (3b6cc31)
    pub fn set_dynamic(&mut self, colliders: Vec<Collider>);
    pub fn set_bodies(&mut self, bodies: Vec<Collider>);
    pub fn set_body_height(&self, height: f32);       // a Cell: callable through &World
    pub fn crouched(&self) -> bool;
    pub fn room_for(&self, feet: Vec3, height: f32) -> bool;
}
impl Collider {
    pub fn translated(&self, offset: Vec3) -> Self;
    pub fn placed(&self, pivot: Vec3, origin: Vec3, rotation: Quat) -> Self;   // turned about pivot, pivot to origin (9b80be6)
}
// movement.rs
pub struct Player { /* … */ #[serde(skip)] pub gravity: Option<f32> }   // a level's physicsvar (ee84af6)
impl Player {
    pub fn spawn(world: &World, eye: Vec3) -> Option<Self>;   // None: no room to stand
    pub fn tick(&mut self, world: &World, input: Controls);
}
impl FixedClock {
    pub fn advance(&mut self, seconds: f64, world: &World, player: &mut Player, input: Controls);
}
// src/arena/drive.rs (since 425d449)
#[derive(Default)]
pub struct Controls { pub wish: Vec2, pub face: Option<(f32, f32)>, pub teleport: Option<Vec3>,
                      pub jump: bool, pub crouch: bool, pub use_pressed: bool, pub use_held: bool,
                      pub fire: Option<u8>, pub weapon: Option<usize>,
                      pub skip: bool }                   // skip since e212c35
// src/arena/script/mod.rs
pub fn floor_map(assets: &mut Assets, spec: &str) -> Result<()>;   // "map x0 y0 x1 y1 cell ztop"
pub fn sight_check(assets: &mut Assets, spec: &str) -> Result<()>; // "map x y z radius [hx hy hz] [cell]" (df6b579)
// src/arena/script/acting.rs
pub fn place_cast(world: &mut World, assets: &mut Assets, map: &crate::bsp::Bsp);
fn ghost_model(assets: &mut Assets, path: &str) -> bool;            // server init says ghost or notsolid (df6b579)
```

## Debugging

| Symptom | Check |
|---|---|
| A character is held at an opening the player can't pass, or walks through a monster clip | Since `5e4bff7` characters pass player clips and stop at monster clips; is `for_characters` set around the move (`acting::tick_all`)? A brush model of player clip only passes characters since `9c18211`. |
| The player stops dead on a slightly tilted floor | Fixed in `5e4bff7` (rounding in the hull clip); `ARENAVM_TRACE_FEET` shows `vz 0` and no movement where it happens. |
| Elite Force II's player stops beside a pipe that isn't in reach | Fixed with issue #37: see [a round body at a curve's edge](#a-round-body-at-a-curves-edge). `ARENAVM_TRACE_FEET` shows where they stand. |
| A climbing or sliding player hangs in mid-air beside a curve | Fixed with issue #85: see [two faces that nearly agree](#two-faces-that-nearly-agree). `ARENAVM_TRACE_FEET` shows the same feet every frame. |
| The player is held inside a character | Since `cb55b46`/`31d1730` only moves further in are stopped; walk away from the body's middle. |
| The player can't stand at a map's start, or falls out | `--arena-walk-check` (83 of 85 maps stand and walk). Known: `m8l1a-drull_ruins2` opens with no room; `m6-deck16_engineering` leaves the player in the air after a short walk. |
| Plan a route over an area | `--arena-floor-map "map x0 y0 x1 y1 cell ztop"`: each cell the floor's depth below `ztop` in 32-unit steps (`0`–`9`, `a`–`z`), `#` inside something, `.` nothing within 1200 units. Use cells of about 20 units: narrow beams and walkways fall between 50-unit cells (`ent-training3`'s beam walkway shows at 20 and not at 50). |
| A level waits on `isplayeronground` | `World::player_grounded` comes from `Player::grounded` each frame (since `425d449`); flying (V) makes it false. |
| A driven player sticks | The drive prints `gave up on '<step>'` and the solid entities just ahead (`World::solid_at`); `ARENAVM_TRACE_FEET=1` shows where it stopped. Doors close 3 s after opening, so a late arrival meets a closed door. |
| A gap or jump seems wrong | `--arena-path-check "map x y z dx dy walk\|crouch\|jump [at]"` runs the real physics and prints distance, end point, highest feet and the hardest landing. |
| Where exactly am I? | `ARENAVM_TRACE_FEET=1` prints feet, vertical speed and ground/air every frame. The overlay shows feet, velocity, grounded, crouched and ladder speed. |
| A door doesn't block | `--arena-walk-check` tests every door closed and open: 63 of 751 don't test as blocking when closed (not yet checked whether by design). |
| A shot stops in mid-air, or a target behind an invisible wall can't be hit | Since `3b6cc31` shots pass clip brushes that aren't solid. Still stopped: is the blocker a solid brush, or an inline model (a forcefield's clip brushes stop shots)? The floor map shows clips as floor or `#`. |
| A character sees or shoots through a wall | `brain::Context::sees` and `brain::fire` use `shot_sweep`: a clip with no solid contents doesn't block sight. |
| A prop blocks more than it shows | Vertex-animated props are solid as a box round their resting mesh (known gap). An effect emitter or other model that shouldn't block at all: does its definition's server init say `ghost` or `notsolid`? Since `df6b579` those get no box. `ARENAVM_PROPS=1` prints every prop box as `prop <id> <name> <path>: <min> to <max>`; the drive's `gave up` line names the solid entities ahead. |
| A turned lift cab's wall blocks its doorway | Since `9b80be6` a bound inline model that has turned collides turned (`Collider::placed`); one that spins collides unturned, and since `38f7dc8` an unbound brush model a script turned collides turned too. Check the cab is bound to the pivot that turns. |
| A creature hangs in the air | Since `38f7dc8` it falls to a floor below if its AI is on and nothing holds it (bound, walking, script move, hidden, dead); with no floor within 4096 units below it stays. `ARENAVM_TRACE=<map>` with the script check prints where each character is ([characters left in the air](../features/falling-characters.md)) |
| Where can a player shoot a target from? | `--arena-sight-check "map x y z radius [hx hy hz] [cell]"`; give a half size for a target bigger than a point. No places listed: the way to it is a crawlway, a hole something opens, or a place the check's radius misses (since `df6b579`). |
