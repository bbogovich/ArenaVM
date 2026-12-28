# Scripted turns (`rotateX`, `rotateZ`, `getAngles`)

## What

A level script turns an entity with `rotateXup`/`rotateXdown`, `rotateYup`/`rotateYdown` and
`rotateZup`/`rotateZdown` (a number of degrees, over the entity's move time) and reads where it
is turned to with `getAngles`. Three changes in 0.9.4's commits make these behave as Ritual's
scripts expect:

- **Turns about the entity's own axes** (since `3e10cb3`). The moves change the entity's own
  pitch (x), yaw (y) and roll (z), as its `angles` map key would. Pitch and roll therefore turn
  it about its own axes, whichever way it faces. Before, they turned it about the world's axes:
  deck 7b's shuttle faces south, so `rotateXdown(18)` on its ramp rolled the ramp sideways instead
  of lowering its far end, and the player couldn't climb into the shuttle for Enterprise visit
  2's repair. Yaw behaves as before.
- **`getAngles` reads 0 to 360** (since `38f7dc8`). Each angle comes back in degrees from 0 up to
  (not including) 360. `m4l1a`'s fallen brace turns in a loop until its roll is below 350; with
  the old answer of -180 to 180 its roll read -0.2 and the loop stopped at once, so the brace
  barely moved. It now runs to 348.8.
- **Script-turned brushes block as turned** (since `38f7dc8`). A brush model a script turned
  (`rotateZdown` on `m4l1a`'s fallen braces) collides in its turned shape. Before, only an entity
  bound to something that turns collided turned; an unbound brush kept its unturned collision.

- **A bound thing's own turn keeps it carried** (since `ad05f01`). Something bound to a mover and
  moved or turned by a script of its own stood still in the world for the move and was re-bound
  wherever it was left. `m4l1a`'s cart body tips over (`rotateXdown`) while the cart runs, so it
  stopped and the player riding it was dropped short of the derail. Now the move is made from its
  place on what it is bound to, which goes on carrying it, and it stays bound where the move
  ends.

`rotateX`, `rotateY` and `rotateZ` (a constant spin, degrees a second) are unchanged, and
spinning props keep their shape unturned.

## How

1. **Asking for the turn.** The `rotate…up`/`down` arm of `commands/movement.rs`
   (`src/arena/script/world.rs`) adds the signed degrees to the pitch (x), yaw (y) or roll (z)
   of the entity's pending move. `Ent::pending` holds the offset and, since `3e10cb3`, the turn
   as a vector of pitch, yaw and roll degrees (before, a quaternion composed in world space).
   Several moves asked for before the move starts add up.
2. **Starting the move.** When the entity has no move under way, `World::tick` takes the pending
   one and starts a `Motion` from the current rotation to `turned_by(rotation, turn)`:
   `turned_by` takes the rotation's yaw, pitch and roll (`EulerRot::ZYX`), adds the turn's
   degrees to each and rebuilds the rotation as yaw about z, then pitch about y, then roll about
   x. The motion slerps between the two over the move time, as before.
3. **Reading the angles.** `getangles` answers `script_angles(rotation)`: the same Euler
   decomposition, each angle in degrees wrapped into 0 to 360 with `rem_euclid`, and a value
   within 0.0005 of 360 taken as 0 so an unturned entity reads exactly 0.
4. **Collision.** `Ent::placed` turns an entity's collision shape when it is bound to something,
   or (since `38f7dc8`) when it has a brush model, and its rotation is not the identity and it is
   not spinning. The turned shape is cached (`Ent::turned`) as for bound entities. A brush starts
   unturned, so any turn it has is the script's; other unbound things keep their shape as it was
   made.
5. **Bound moves** (since `ad05f01`). A `Motion` started while the entity is bound records its
   offset on the parent (`Motion::bound_from`). `World::tick` then doesn't place the entity by
   the move itself; the bound pass places it at the parent's origin plus the parent's rotation
   applied to that offset and the share of the move done so far (in the parent's frame), and at
   the end re-binds it at the new offset. A thing bound after its move began still goes where the
   move takes it.

```mermaid
flowchart TD
    S["$ramp.rotateXdown(18)"] --> P["pending turn += (-18, 0, 0)<br/>pitch, yaw, roll degrees"]
    P --> T["World::tick: no move under way"]
    T --> M["Motion: rotation → turned_by(rotation, turn)<br/>angles added in the entity's own frame"]
    M --> C["Ent::placed: a brush model collides turned"]
    G["$brace.getAngles()"] --> A["script_angles: 0 to 360"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `Ent::pending` (offset and pitch-yaw-roll turn, since `3e10cb3`); `turned_by`; `script_angles` (`38f7dc8`) and the `rotatexup` … `rotatezdown` and `getangles` arms in `commands/movement.rs`; `World::tick` (starting a move); `Ent::placed` (brush models turned, `38f7dc8`); `Motion::bound_from` and the bound pass of `World::tick` (`ad05f01`); test `a_bound_thing_turned_by_a_script_keeps_following_what_it_is_bound_to` |
| `src/arena/script/acting/moving_tests.rs` | A test lift's pending move written as `(offset, Vec3::ZERO)` |

## Why

- **The scripts mean the entity's own angles.** Ritual's scripts turn ramps, doors and wreckage
  as if editing the entity's `angles`: deck 7b's shuttle ramp is pitched down to lower its far
  end. A world-axis turn only matches that for an entity facing along the world's x axis.
- **Adding to Euler angles, not composing quaternions.** Adding degrees to pitch, yaw and roll is
  exactly what changing `angles` does, and it keeps the yaw a script sees unchanged by a pitch.
- **The range is what the scripts test.** `m4l1a`'s brace loop compares the roll with 350, which
  only works on a 0 to 360 scale; nothing in the scripts driven so far relies on negative angles.
- **A bound thing stays bound.** The cart's body is bound to the cart so that it rides with it;
  its own tip is a change to where it sits on the cart, not a reason to leave it.
- **Brushes turn their collision; props don't.** A turned brace or ramp is walked on or blocks
  the way, so it must collide as drawn. Turning a shape every frame is too slow for spinning
  props, which keep the old behaviour.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_pitch_turn_is_about_the_entitys_own_axis` (`world.rs`, `3e10cb3`) | Pass: at yaw 0, -90 and 180 a pitch of -18 lowers the point 380 units behind by 380·sin 18°, and the entity still faces the same way |
| Unit test `scripts_read_angles_from_0_to_360` (`commands/movement.rs`, `38f7dc8`) | Pass: a roll of -5 reads 355, a yaw of -90 reads 270 |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/ent-deck1-visit2.drive`, from the arrival after `m3l2` | The shuttle's ramp lowers its far end; the drive walks up it, completes `IGM2RepairShuttle` and loads `m4l1a-attrexian_station` (at `3e10cb3`) |
| `m4l1a-attrexian_station` in the real loop, the bay fight | The fallen brace's loop runs to a roll of about 348.8 (at `38f7dc8`) |
| Unit test `a_bound_thing_turned_by_a_script_keeps_following_what_it_is_bound_to` (`world.rs`, `ad05f01`) | Pass: a body tipping while its cart moves 100 units ends with the cart |
| `scripts/drives/ef2/m4l1a-attrexian_station.drive`, the bay | The drive climbs the crate stack onto the fallen brace by its hinge and walks down it onto the catwalk (at `5e4bff7`) |
| The same, from the cart-puzzle save | The player rides the cart to the derail (at `ad05f01`) |
| `scripts/check.sh` | Passes (`3e10cb3`, `38f7dc8`, `ad05f01`) |

Known gaps: there is no unit test of a script-turned brush's collision; since `5e4bff7` the
`m4l1a` drive walks on the turned brace, which is the only run check of it. See
[level scripts](../architecture/level-scripts.md) and
[collision and movement](../architecture/collision-movement.md).
