# Secret map 2: the search fighters (`secret2`)

| | |
|---|---|
| Part of | Bonus holodeck programs, unlocked from the main menu's Secrets page |
| Reached from | Main menu, Secrets, "Secret Map 2": enabled once `g_secretCount` is 20 or more. See [`secret1`](secret1.md#how-it-is-reached) |
| Leads to | Back to the main menu: the script fires a level change with no map, then `disconnect` |
| Script | `maps/secret2.scr` |
| ArenaVM status | `--arena-visit-check` stops waiting for the first fighter to be shot. The fighters' return fire isn't implemented. Not hand-tested on 0.8.4. |

## What happens

An open area at night in rain, staged as a holodeck program. The player starts at
(-656, -272, 704) with the phaser (STX), compression rifle, field assault rifle and photon burst,
100 armour and the photon burst in hand; `givePlayerAmmo` keeps plasma and Federation ammunition
at 400. Objective: `secretObjectiveS2`.

Three Drull fighters (`vehicle/drull-fighter.tik`, `search_fighter1`..`3`) come one after another.
Each fades in, flies a looping spline (`search_path1`..`3`) with a search beam under it, and has a
target area (`search_fighterN_targetarea`) bound to it. While the beam is within 2048 units of the
player, the fighter fires pairs of Idryll photon balls
(`projectile/projectile-photonball-idryll-secret.tik`) at the player. Three hits on the target
area destroy the fighter, and the next one starts. After the third, the objective completes, the
holodeck grid returns, and the script fires a level change with an empty map and then sends
`disconnect`.

The script includes the `m6-exterior` globals and the tricorder scripts but doesn't appear to use
them here.

## Enemies

| Enemy | Model | Count |
|---|---|---|
| Drull search fighter | `vehicle/drull-fighter.tik` (script models) | 3, one at a time, 3 hits each |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| End | `levelComplete`, after the third fighter | Level change with no map, then `disconnect` |
| Fall catcher | `trigger_teleport` at (-544, -128, -304) | Returns the player to (-224, -256, 712) |
| Secrets | None | |

## ArenaVM status

- `--arena-visit-check secret2` (a staged check, not a play-through) shows `secretObjectiveS2` at
  5 seconds and stops at 50 seconds with no triggers left and 3 threads waiting: `beginStage1`
  (waiting for the first fighter's three hits), its beam loop `moveLight`, and the ammunition loop.
  The check doesn't shoot.
- `projectileAttackEntity` launches the fighters' projectiles (December 2026, unit test only; not
  played here). `followpath` is on ArenaVM's list of commands left for a later phase
  (`src/arena/script/world.rs`); whether the fighters fly their paths has not been re-checked.
- Not hand-tested on 0.8.4. For the menu, see [`secret1`](secret1.md#arenavm-status).

## Sources

Read from the player's own data at run time: the map's entities, the level script, the secrets
menu under `loc/Eng/ui/`, and the objective text under `loc/eng/`. No dialogue or script bodies
are copied here.
