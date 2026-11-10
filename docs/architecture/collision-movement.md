# Collision and movement

How the player stands, walks, climbs and lands. Both modules are Looking Glass's (written for
Alice), made profile-aware so EF2's body, speeds, crouch, ladders and falling damage use the same
code. Plan phase: [4 Walk](../implementation-plan/phase-4-walk.md), with ladders, crouch and
falling damage added in [7 Game](../implementation-plan/phase-7-game.md). Files:

| File | Role |
|---|---|
| `src/collision.rs` | Continuous box sweeps against convex brush hulls and patch facets, plus dynamic colliders (doors, script-moved entities, characters); since `3b6cc31` a shot's sweep that passes clip brushes |
| `src/movement.rs` | The player body: fixed 120 Hz steps, ground detection, stepping, sliding, jumping, swimming, ladders, landing speed |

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
    I & K & L --> M["gravity unless held on a ladder"]
    M --> N["slide; try a step up of 18 units"]
    N --> O["ground test: normal.z ≥ 0.65"]
    O --> P{"just landed?"}
    P -->|yes| Q["landings += 1<br/>landing_speed = downward speed<br/>(halved in water)"]
```

The game loop, not `movement.rs`, turns `landings` and `landing_speed` into damage using the
profile's `hard_landing` table ([falling damage](../features/falling-damage.md)), and decides
when the player is on a ladder ([ladders](../features/ladders.md)).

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
| `Trace` | `collision.rs` | Fraction, end, normal, start/all solid |
| `PLAYER_HALF`, `PLAYER_CENTER`, `SKIN` | `collision.rs` | Body box constants (Alice's 56-unit body; EF2 overrides the height) |
| `Player` | `movement.rs` | Feet, velocity, grounded, `ladder: Option<f32>`, `landings`, `landing_speed`, swimming |
| `Player::tick`, `Player::spawn`, `Player::new` | `movement.rs` | Step the body; place it |
| `Controls` | `movement.rs` | `wish`, `jump`, `run`, `use_pressed`, `swim`, `rise` |
| `FixedClock` | `movement.rs` | Runs `tick` at `FIXED_DT` = 1/120 s regardless of frame rate |
| `STEP_HEIGHT` (18), `GROUND_Z` (0.65), `GRAVITY` (800) | `movement.rs` | Movement constants |
| `drive::Controls`, `drive::Seen` | `src/arena/drive.rs` | What a drive asks of the controls each frame; what it sees (since `425d449`) |
| `script::World::player_grounded` | `src/arena/script/world.rs` | The player's footing for `isplayeronground` (since `425d449`) |
| `script::floor_map` | `src/arena/script/mod.rs` | `--arena-floor-map` (since `425d449`) |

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
// movement.rs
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
```

## Debugging

| Symptom | Check |
|---|---|
| The player can't stand at a map's start, or falls out | `--arena-walk-check` (83 of 85 maps stand and walk). Known: `m8l1a-drull_ruins2` opens with no room; `m6-deck16_engineering` leaves the player in the air after a short walk. |
| Plan a route over an area | `--arena-floor-map "map x0 y0 x1 y1 cell ztop"`: each cell the floor's depth below `ztop` in 32-unit steps (`0`–`9`, `a`–`z`), `#` inside something, `.` nothing within 1200 units. Use cells of about 20 units: narrow beams and walkways fall between 50-unit cells (`ent-training3`'s beam walkway shows at 20 and not at 50). |
| A level waits on `isplayeronground` | `World::player_grounded` comes from `Player::grounded` each frame (since `425d449`); flying (V) makes it false. |
| A driven player sticks | The drive prints `gave up on '<step>'` and the solid entities just ahead (`World::solid_at`); `ARENAVM_TRACE_FEET=1` shows where it stopped. Doors close 3 s after opening, so a late arrival meets a closed door. |
| A gap or jump seems wrong | `--arena-path-check "map x y z dx dy walk\|crouch\|jump [at]"` runs the real physics and prints distance, end point, highest feet and the hardest landing. |
| Where exactly am I? | `ARENAVM_TRACE_FEET=1` prints feet, vertical speed and ground/air every frame. The overlay shows feet, velocity, grounded, crouched and ladder speed. |
| A door doesn't block | `--arena-walk-check` tests every door closed and open: 63 of 751 don't test as blocking when closed (not yet checked whether by design). |
| A shot stops in mid-air, or a target behind an invisible wall can't be hit | Since `3b6cc31` shots pass clip brushes that aren't solid. Still stopped: is the blocker a solid brush, or an inline model (a forcefield's clip brushes stop shots)? The floor map shows clips as floor or `#`. |
| A character sees or shoots through a wall | `brain::Context::sees` and `brain::fire` use `shot_sweep`: a clip with no solid contents doesn't block sight. |
| A prop blocks more than it shows | Vertex-animated props are solid as a box round their resting mesh (known gap). |
