# Fading

## What

Characters and models that a script fades are drawn part see-through while the fade runs, so
they blend in and out instead of popping. A character's carried weapon fades with it. The
transporter effects that bring characters in and take them away (`displayeffect TransportIn`,
`TransportOut`) fade the character over 1.5 s (**assumed**); since `e24fcb9` the beam is drawn over it too
([transporter beam](transporter-beam.md)).

## How

1. **Opacity on the entity.** `Ent::alpha` is the opacity now and `Ent::alpha_fade` (from, to,
   start, time) where it is heading. Script commands set them in `commands/entities.rs`:
   `alpha <a>` sets it at once; `fadein <time> [to]`, `fadeout <time> [to]` and `fade <time>
   [to]` move from the current opacity to `to` (default 1 for `fadein`, 0 otherwise).
2. **Transport effects.** `displayeffect TransportIn` fades from 0 to 1, `TransportOut` from the
   current opacity to 0, both over `TRANSPORT_TIME` (1.5 s).
3. **Each tick.** `World::tick` advances every fade. Below 0.05 an entity is gone: it is not
   drawn (`World::render_id`) and not solid (`World::colliders`); crossing that line marks the
   collision as changed.
4. **Handing it to the renderer.** Each frame the game loop sets `Scene::fades` from
   `World::fades()`: every showing entity with opacity below 1, by renderer id, with its carried
   weapon, sorted for binary search.
5. **Drawing.** `Scene::draw` moves a fading batch from the opaque pass to the transparent one.
   In `draw_batch` each layer of a fading batch is drawn as Alice's translucent skins are:
   vertex alpha scaled by the opacity, opaque layers switched to alpha blending, no alpha test,
   no depth writes, and multiplying layers faded towards their neutral colour
   (`render_fx::filter_fade`), so nothing leaves a dark silhouette.

```mermaid
flowchart LR
    S["alpha, fadein, fadeout, fade,<br/>displayeffect Transport…"] --> E["Ent::alpha, alpha_fade"]
    E --> T["World::tick: advance;<br/>< 0.05 gone and not solid"]
    T --> F["World::fades → Scene::fades"]
    F --> D["Scene::draw: fading batch<br/>to the transparent pass"]
    D --> B["draw_batch: alpha blend, no depth write,<br/>filter_fade on multiplying layers"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `Ent::alpha`, `Ent::alpha_fade`, `TRANSPORT_TIME`; `World::fades`, `World::render_id`, `World::transforms`; `alpha`, `fadein`, `fadeout`, `fade`, `displayeffect` in `commands/entities.rs`; fades in `World::tick` |
| `src/arena/viewer/draw.rs` | `level.scene.fades = level.world.fades()` before drawing |
| `src/render.rs`, `src/render/batch_draw.rs`, `frame.rs` | `Scene::fades`, `DrawContext::fade`; `fading_pass`, called by `draw_batch`; the opaque/transparent split in `Scene::draw` |
| `src/render_fx.rs` | `filter_fade` (shared with Alice's skins) |

## Why

- **Through the transparent queue.** A see-through character has to be drawn after what is
  behind it and must not hide it in the depth buffer. The transparent queue already sorts and
  draws without depth writes, and Alice's translucent skins already blend this way, so no new
  path was written. Alice never sets `Scene::fades`, so its drawing is unchanged.
- **Gone below 0.05.** The cut-off predates blending; it keeps an all-but-invisible entity from
  blocking the player.
- **1.5 s for the transporter.** The effect's timing is in the game's code, which is never read.
  The training scripts wait about this long around it (**assumed**). Before `1473278`,
  `TransportIn` faded over 0.3 s that could not be seen, and `TransportOut` did nothing.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_script_fade_hides_a_thing_once_it_has_gone`, `something_faded_out_stops_blocking_the_way_and_back_again` (`src/arena/script/acting/commands.rs`, `acting/pushing.rs`) | A faded thing is hidden once gone; it stops blocking below 0.05 and blocks again when it returns |
| `ARENAVM_LOOK=<targetname> ARENAVM_CAPTURE_EVERY=60 arenavm --data <discs> --map ent-training1 --frames N --capture out.png` | Captures of a character arriving: half see-through mid-fade with the room visible through them, then solid |
| `--validate-all` (Alice) | Still passes: Alice's skins are unchanged |
| Hand test: the first training level | The instructor fades in and out rather than popping |

Introduced in `1473278` ("Fade characters and models by their opacity"). After 0.8.6.
