# Mission 1: The Borg sphere

| | |
|---|---|
| Maps | 7, with one branch: `m1l2b` and `m1l2c` are both played, in an order the player chooses |
| Reached from | [`m0-intro`](m0-intro.md), whose script changes level to `m1l1a-borg_sphere` |
| Leads to | [Mission 2](mission-02.md), starting at [`m2l0-sfa`](m2l0-sfa.md) |
| ArenaVM status | Every map reaches its exit in `ARENAVM_VISIT_FIGHT=1 ARENAVM_VISIT_LEVELS=8 --arena-visit-check m1l1a-borg_sphere` (November 2026), through `m1l2c`, `m1l2b` and `m1l3` to `m2l0-sfa`. In the real loop (November 2026) m1l1a plays to Chell's release and stops at `forcefield_green3`, whose power coupling wasn't found in a player's sight (see the m1l1a note). |

## Maps in order

| # | Map | What it is | Exit |
|---|---|---|---|
| 1 | [`m1l1a-borg_sphere`](m1l1a-borg_sphere.md) | Arrival on the sphere, then freeing Chell | `trigger_changelevel` entity to `m1l1b` |
| 2 | [`m1l1b-borg_sphere`](m1l1b-borg_sphere.md) | Rescuing Chang down a large elevator shaft | `trigger_changelevel` entity to `m1l1c` |
| 3 | [`m1l1c-borg_sphere`](m1l1c-borg_sphere.md) | Saving Telsia at a Borg terminal | Script, after the lift scene, to `m1l2a` |
| 4 | [`m1l2a-borg_sphere`](m1l2a-borg_sphere.md) | Destroying the node that jams the team's weapons | Two `trigger_changelevel` entities: west to `m1l2b`, east to `m1l2c` |
| 5 / 6 | [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md) | Generators 1 and 2 | To `m1l2c` if visited first, to `m1l3` by script if visited second |
| 5 / 6 | [`m1l2c-borg_sphere`](m1l2c-borg_sphere.md) | Generator 3 | To `m1l2b` if visited first, to `m1l3` by script if visited second |
| 7 | [`m1l3-borg_boss`](m1l3-borg_boss.md) | Fight with an advanced Borg drone | Script, after the boss dies, to `m2l0-sfa` |

## The branch

`m1l2a` has two exits, and nothing in the script locks either of them. The player picks one,
and both branch maps are always played, so the route is either `m1l2a`, `m1l2b`, `m1l2c`, `m1l3` or
`m1l2a`, `m1l2c`, `m1l2b`, `m1l3`.

One flag, `game.m1l2_SecondLevelComplete`, decides what each branch map does. `m1l2a` sets it to 0.
The branch map played first sets it to 1 once its last generator is down. It then opens a
forcefield in front of its crossing into the other map. When the player arrives at the other map's
junction start, that map removes its own crossing back, so each crossing is used once and the
route is never a loop. The branch map played second sees the flag at 1. After its last generator
falls, it plays the ending scene and changes level to `m1l3-borg_boss`. The three generator
objectives are counted in the order the generators fall, not by map. See
[`m1l2b-borg_sphere`](m1l2b-borg_sphere.md#branches) for the details.

ArenaVM can't reproduce the second visit yet. It ignores the `trigger_changelevel` spawn spot
and always uses the first-named start, and it doesn't appear to run the arrival start's thread.
See the branch map notes.

## Summary

Voyager is held by a Borg dampening field, and the Hazard Team beams onto the Borg sphere that
produces it. Interference scatters them as they arrive. Munro and Chang fight their way down and
free Chell from a forcefield cell. A Borg arm then seizes Chang, and Munro and Chell ride a huge
elevator down to reach him before assimilation, so he can be beamed back to Voyager. Next they find
Telsia under attack at a Borg terminal. Munro has to destroy the node powering the drones before
she is overwhelmed.

With Chang gone, the other three go further in. They destroy a node that jams their weapons, then
take down the three field generators, which are split between two sections of the sphere. Each
generator has to be unshielded and then overloaded with the tricorders. When the field falls the
team beams out, but Munro is pulled back into the sphere alone. There he fights an armoured
advanced drone, weakens it by knocking out its adaptive nodes, and is brought home once it dies.

## Sources

Read from the player's own data: the seven level scripts and their includes under `maps/m1/`, the
maps' entity lumps (read from the BSPs), and the objective and dialogue text under `loc/eng/`. No
dialogue or script bodies are copied here.
