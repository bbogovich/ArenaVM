# Transporter beam

## What

Since `e24fcb9`, a character beaming in or out (`displayeffect TransportIn` or `TransportOut`)
shimmers with the transporter beam while it fades: its body is drawn a second time in the game's
beam shader, an additive scrolling sparkle, which rises and falls over the 1.5 s effect. Before,
the character only faded ([fading](fading.md)).

Since `082c2ca` a weapon a character holds fades and goes with it. In `m1l1a`'s transporter room
the team's weapons stayed, faint, over the empty pads after `TransportOut`: the weapon was given
its holder's opacity in the fades list, but an entity is hidden only when its own opacity is below
0.05, and the weapon had none of its own. It now takes its holder's opacity each frame and is
removed with its holder ([AI movement](ai-movement.md)).

Since `9d2d7e5` the times, shader, sparkle and sound of `displayeffect` come from the gameplay
database (`TransportIn`, `TransportOut`, `FadeIn`, `FadeOut`); before, the two fades did nothing.
The character can still move while it beams.

## How

1. **Choosing the shader.** The game's `fx.shader` has `transport`, `transport-borg`,
   `transport-idryll` and `transport-romulan`. Which kind uses which shader is in the game code,
   so `beam_shader` matches the effect's second argument by name (**inferred**): lower-cased,
   with `noanim` and `attach` dropped from the end; empty or `federation` gives `transport`,
   anything else `transport-<kind>` (`Idryll` → `transport-idryll`).
2. **On the entity.** `displayeffect` in `commands/entities.rs` starts the fade as before and sets
   `Ent::beam` to the shader and the start time.
3. **Active beams.** `World::beams()` lists each character (with an actor, not removed) whose beam
   started less than `TRANSPORT_TIME` (1.5 s, **assumed**) ago: its renderer id, origin,
   rotation, shader and strength `sin(π·t)` for `t` from 0 to 1, so strongest half way.
4. **Loading the shader.** Each frame `run` calls `Scene::prepare_beam` for each beam's shader,
   then sets `Scene::beams`. `prepare_beam` loads a shader's layers once into `beam_layers`,
   falling back to `transport` when the named shader doesn't exist, and makes the blend
   materials the layers need if the map had none.
5. **Drawing.** In the transparent pass of `Scene::draw`, for each beam, each of the character's
   live batches is drawn again with its layers swapped for the beam's (`Layer::share`), faded by
   the strength (`DrawContext::fade`), then its own layers put back.

```mermaid
flowchart TD
    S["displayeffect TransportIn / TransportOut kind"] --> F["Ent::alpha_fade (1.5 s)"]
    S --> B["beam_shader(kind) → Ent::beam (shader, start)"]
    B --> WB["World::beams(): id, origin, rotation,<br/>shader, sin(π·t)"]
    WB --> P["Scene::prepare_beam<br/>(fallback: transport)"]
    P --> SB["Scene::beams"]
    SB --> D["transparent pass: live batches again<br/>in the beam's layers, fade = strength"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `beam_shader`, `Ent::beam`, `World::beams`, `TRANSPORT_TIME`; `displayeffect` in `commands/entities.rs` |
| `src/arena/viewer/draw.rs` | `prepare_beam` and `scene.beams` in `run` |
| `src/arena/script/acting/carrying.rs`, `acting.rs` | `carry_weapon` (the holder's opacity, since `082c2ca`); `tick_all` (the weapon removed with its holder); test `a_held_weapon_fades_with_its_holder_and_goes_with_it` |
| `src/render.rs`, `src/render/effects.rs`, `frame.rs` | `Scene::beams`, `Scene::beam_layers`, `Scene::prepare_beam`, `Layer::share`; the beam drawing in `Scene::draw` |

## Why

- **Match by name.** The table from effect kind to shader is in the game's code, which is never
  read. The shader names follow the kinds closely, so a name match with a fallback to the plain
  `transport` beam covers the kinds the scripts use. This is an **inferred** behaviour, listed
  under [deviations](../deviations/index.md#inferred-behaviours-not-deviations-but-not-confirmed).
- **Draw the body again.** The beam shader is meant to be drawn over the character's body, so its
  live surfaces, already skinned for the frame, are drawn a second time in the beam's layers
  rather than building separate geometry.
- **Strongest half way.** A sine over the effect brings the beam up as the character appears or
  goes and lets it die away at the ends. The curve is ArenaVM's choice.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_CAPTURE_EVERY=<frames> arenavm --data <discs> --map m1l1a-borg_sphere --frames N --capture out.png` over the opening beam-out | At its peak the team members shimmer with the beam texture while fading |
| A capture 37 s into `m1l1a` | No weapons left floating over the empty pads (at `082c2ca`; four before) |
| `scripts/check.sh` | Passes |

There is no unit test of the beam; `e24fcb9` was checked by capture and the gate. The held
weapon's fade has a unit test since `082c2ca`.

Known gaps (`KNOWN_ISSUES.md`): the beam's sound and particles aren't played; the kind-to-shader
match is by name.
