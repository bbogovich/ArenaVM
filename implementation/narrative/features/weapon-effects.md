# Weapon effects

## What

Since `b03b4dd` shots look as their definitions describe them: the player's beams, muzzle flashes
and impacts; characters' muzzle flashes and impacts; what a projectile trails in flight, its
explosion's debris and the mark it leaves on a wall. Effects on the hands' tags ride the hands and
are drawn over them; impacts lie on the face the shot hit.

Before, every shot was a plain line and every projectile a small ball: the effect blocks on
weapon clips, the emitters weapons and projectiles set up, and explosions' spawns were never run.
A line is still drawn for a character's shot whose weapon shows nothing, and a ball for a
projectile whose definition shows nothing in flight.

Since `d43a6b2` a temporary model with a definition is drawn as its mesh and tumbles, not as a
flat square, and scripted and map effects run too ([script and map effects](effects.md)).

## How

1. **Reading the blocks.** In a definition, a `( ... )` block after an event or an emitter holds
   that effect's settings, one per line. `rig::sections` attaches it: to the event as
   `ClipEvent::block`, or, for `tagbeamemitter`, `tagemitter` and `originemitter` lines in
   `init { client { } }`, to an `EmitterDef` in `Rig::emitters`.
2. **Settings.** `fx::read_spawn` turns a block into a `Spawn`: the model (and so the shader),
   count, life, scale (`scale`, `scalemin`, `scalemax`), `scalerate`, `scaleupdown`, alpha,
   colour, `dofade`, `fade`, `fadein`, velocity and `randvel` (also along the tag's axes), `accel`,
   offsets, roll and roll rate, `align`, `hardlink`, trace length, hit filters, collision and
   bounce, beam shader and length, spawn rate and `startoff`. A number may be fixed or `random`,
   `crandom`, `randomrange` or `crandomrange` (`Pick`). A model `name.spr` draws with the shader
   `name`; a model definition (`models/fx/*.tik`) draws as a sprite in its first surface's shader
   (`model_shader`, cached in `Fx::shaders`).
3. **Clip events.** Commands `acting::clip_events::apply_event` doesn't know go to `fx::clip_event`:

    | Event | Effect |
    |---|---|
    | `tagspawn`, `originspawn` | Sprites at a tag (or the origin), along the tag's axes; `hardlink` ones ride their owner |
    | `tagtraceimpactspawn` | Sprites where the shot ended (`shot_end`), 1.5 units off the surface, facing out of it, if it hit what `hitworld`/`hitentities` allow |
    | `tagbeamspawn` | A beam from the tag to where the shot ended, for the spawn's life |
    | `emitteron`, `emitteroff` | Switches the owner's emitter of that name, setting up its emitters on first use |
    | `tagdlight`, `originbeamspawn` | Since `c2e4fb5` a muzzle flash lights what is near ([lights](lights.md)); since `9ba4c2a` `originbeamspawn` throws beams |
    | `origindlight`, `swipeon`, `swipeoff` | Accepted; nothing drawn |

    `apply_event` runs for every skeletal model's clips, so these events on a character's or
    prop's own clips reach `fx::clip_event` too, not only the hands'. `ARENAVM.md` at first
    described the effects as run for weapons, projectiles and explosions only; `e26a6f3`
    corrected it to match the code: every model on a skeleton runs its clips' spawn and beam
    blocks and the emitters its `emitteron` events start, and vertex-animated props run no clip
    events.

4. **Where the shot went.** The player's `arsenal::shoot` leaves the shot in `Fx::shot` (from the
   eye to where the trace stopped, and whether it hit someone) instead of drawing a line.
   `shot_end` uses it for 0.25 s, otherwise traces along the view (the hands) or the entity's
   facing.
5. **Characters.** `brain::fire` calls `fx::weapon_fire` for the weapon the character carries:
   the effect events at the start of its `fire`, `fire1` or `fire-mode1-1` clip run, and an `emitteron` of a beam
   emitter gives one beam of 0.1 s. A line (`World::tracers`) is drawn only if nothing showed.
6. **Projectiles.** `arsenal::launch` calls `fx::launch`: the projectile's emitters, owned by its
   `Flying::id`, and the spawns at the start of its `idle` clip; `Flying::shown` records whether
   anything showed. On a hit, `tick_flying` leaves an impact mark on a wall (`fx::mark`, from
   `impactmarkshader` and `impactmarkradius`) and runs the explosion (`fx::burst`: its sounds and
   `originspawn` debris, facing out of the wall).
7. **Each step.** `fx::tick` runs after the characters in `acting::tick`: beam emitters on an
   entity give a beam for the frame from their tag to where the shot ends; other emitters spawn at
   `spawnrate` a second; emitters whose owner is gone are dropped. Linked sprites follow their
   owner; others move with velocity and `accel`, bouncing off the world if they collide. At most
   3,000 sprites live at once (`MAX_PARTICLES`); past that, the oldest go.
8. **Drawing.** `fx::draws` gives the world's draws and those over the hands (sprites linked to the
   hands). Each sprite's opacity follows `dofade`/`fadein`, its scale `scalerate` and
   `scaleupdown`. The game loop draws the world's with `Scene::draw_effects` after the opaque and
   transparent passes, before `render_fx::finish`, and those over the hands after
   `Scene::draw_overlay`, with the hands' near plane.
9. **In the renderer.** `Scene::draw_effects` groups the draws by shader, loads each shader's
   layers once (`Scene::effect_layers`; a shader with no image draws nothing), and builds quads:
   a sprite is its first image's size times its scale (or a size in world units, for marks),
   facing the view unless it lies flat, rolled; a beam is a quad from end to end turned to face
   the view. Each layer is one pass in the sorted transparent queue (`render_fx::submit`), with no
   depth write, additive layers fading by the vertex alpha; so all quads that share a shader layer
   go out in one draw.

```mermaid
flowchart TD
    DEF["weapon / projectile / explosion definition"] --> SEC["rig::sections:<br/>ClipEvent::block, Rig::emitters"]
    SEC --> RS["fx::read_spawn → Spawn"]
    HAND["hands' clip events"] --> CE["fx::clip_event"]
    CHAR["brain::fire"] --> WF["fx::weapon_fire"] --> CE
    SHOT["arsenal::shoot → Fx::shot"] --> SE["shot_end"]
    SE --> CE
    LA["arsenal::launch"] --> FL["fx::launch: emitters, idle spawns"]
    HIT["tick_flying: hit"] --> MK["fx::mark"]
    HIT --> BU["fx::burst: sounds, debris"]
    RS --> CE & FL & BU
    CE & FL & BU & MK --> P["Fx::particles, Fx::beams, emitters"]
    P --> TK["fx::tick (each step)"]
    TK --> DR["fx::draws → world, over the hands"]
    DR --> DE["Scene::draw_effects:<br/>by shader, quads, one pass per layer"]
    DE --> Q["render_fx sorted transparent queue"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/fx.rs` | `Fx`, `Shot`, `Spawn`, `read_spawn`, `Pick`, `model_shader`, `Particle`, `Beam`, `Emitter`, `Owner`, `Shape`, `Draw`, `MAX_PARTICLES`; `clip_event`, `weapon_fire`, `launch`, `burst`, `mark`, `tick`, `draws`, `shot_end`, `tag_frame` |
| `src/arena/actors/rig.rs` | `Block`, `ClipEvent::block`, `EmitterDef`, `Rig::emitters`; `sections` |
| `src/arena/script/acting/clip_events.rs`, `acting.rs` | `apply_event` (other events to `fx::clip_event`); `tick_all` calls `fx::tick` |
| `src/arena/script/arsenal.rs` | `shoot` (sets `Fx::shot`), `launch`, `Flying::id`, `Flying::shown`, `Round::mark`, `Round::explosion`, `tick_flying` |
| `src/arena/script/brain.rs` | `fire` (calls `fx::weapon_fire`) |
| `src/arena/script/world.rs` | `World::fx` |
| `src/render/effects.rs` | `Scene::draw_effects`, `Scene::effect_layers`, `Scene::has_shader` |
| `src/arena/viewer/draw.rs` | `run`: effects drawn in the world and over the hands; lines and balls only for what nothing shows |

## Why

- **From the data.** Every effect is already described in the definitions; reading their blocks
  gives each weapon its own look with no table per weapon in the engine.
- **One sprite or beam per quad, batched by shader.** Effects come and go every frame, so they are
  built as quads each frame and handed to the same sorted transparent queue as the world's
  see-through surfaces, so they blend in the right order with them. Grouping by shader puts every
  quad of one layer into one draw call; frame time was unchanged within noise.
- **Over the hands.** Effects linked to the hands (a muzzle flash) would be cut by nearby walls if
  drawn with the world, so they are drawn with the hands' near plane, after them.
- **Assumed numbers.** The game code, never read, turns some settings into sizes and times. A
  sprite's size (its image's size times `scale`), `scalerate` (a fraction of the first size a
  second), `dofade t` (fading from t seconds to the end of its life) and an impact mark's life
  (10 s, fading over the last 2) are **assumed**, as is drawing a model definition as a sprite in
  its first surface's shader; they are listed under
  [deviations](../deviations/index.md#assumed-values-not-deviations-but-not-measured).

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_GOD=1 ARENAVM_GIVE=<phaser .tik> ARENAVM_FIRE=1 ARENAVM_CAPTURE_EVERY=<frames> arenavm --data <discs> --map ent-training_weap1 --frames N --capture out.png` | The phaser's beam from the barrel with a flash at the barrel |
| The same with the compression rifle on `ent-training1` | Its beam, flare and impact glow; with `ARENAVM_FIRE=2`, its projectile's trail and the explosion's debris |
| A map where mercenaries fire (in a capture) | Their weapons' muzzle flashes, no lines |
| `ARENAVM_TRACE_FRAME=1` with `--view-from` while firing | Frame time as before the change, within noise ([how to measure](performance.md#how-to-measure)) |
| `scripts/check.sh` | Passes |

There is no unit test of the effects; `b03b4dd` was checked by captures in the real game loop.

Known gaps (`ARENAVM.md`, `KNOWN_ISSUES.md`): dynamic lights (`tagdlight`), swipes, beam segments
and jitter, and `uselasttrace` reusing the exact trace aren't done; projectiles that have a model
(grenades, torpedoes) show only their trails; temporary models that are model definitions are
drawn as sprites; attached models and render effects on clips aren't run; vertex-animated props
run no clip events (see How, step 3).
