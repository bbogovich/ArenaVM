# Projectiles, grenades and bullets

## What

| Piece | What happens | Since |
|---|---|---|
| Enemy projectiles | They hit the player; the player's own side's pass by (**assumed**). Before, every bolt passed through the player | `b2f9cec` |
| Creatures | The clip event `proj` fires from the tag at the enemy with the event's speed, offset, lead, spread and arc, so lurkers spit and chewers and large bugs shoot | `7a5c1e2` |
| Scripted launches | `projectileattackentity` flies straight at a target; with an angle it is lobbed to land on it under the level's gravity and goes off when due (T-33) | `663b347`, `4c6e449` |
| Shooting them down | The player's instant shots hit projectiles that take damage (not those marked `proj_NotShootable`); they go off where they are. Characters' shots don't | `4c6e449` |
| Charged throws | Charge sets the speed between `minspeed` and `speed`, or picks a model; `addvelocity` and the player's forward speed are added; a projectile goes off after its `life` (5 s by default) | `544a3a9` |
| Bouncing | `bouncetouch` ones bounce off what can't be hurt and come to rest on level ground; `triggerProjectile` sets off the player's grenades. `stickontouch` and `controlProjectile` aren't done | `544a3a9` |
| Stray bullets | The spread is added in units at the end of the bullet's range, not as an angle. Enemy projectiles fly straight; the player's weapons fire all the bullets their data gives | `42a33d3` |
| Doors | A shot starts on its shooter's side of whatever solid is between, so a mouth through a shut door spits at the door | `ba7cb0e` |

The `42a33d3` rule replaces the older spread in radians for bullets (see
[enemy combat](enemy-combat.md)). Grenades and torpedoes still show only their trails.

## How

`src/arena/script/arsenal.rs` holds the flight: `launch_at`, `lob`, `launch_lobbed`, `bounced`,
`release_charge`, `shot_down`, `stray`. The DLL addresses behind the lob (`0x101ddfcc`,
`0x10211790`), the shoot-down (`0x1035aef8`) and the charge (`0x10347384`, `0x10352f6e`,
`0x103408e4`) are in `ARENAVM.md`.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `launch_at`, `lob`, `launch_lobbed`, `release_charge`, `bounced`, `shot_down`, `stray`, `burst` |
| `src/arena/script/acting/clip_events.rs` | The `proj` clip event and `projectileattackentity` tests |

## Why

The weapon and projectile definitions give speeds, lives and bounces; how they combine was read
from `gamex86.dll`.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_shot_sends_its_bullets_and_each_strays_by_its_spread_over_its_range`, `a_charge_sets_the_speed_of_a_shot`, `a_charge_picks_the_projectile`, `a_grenade_bounces_comes_to_rest_and_goes_off_in_its_time`, `the_second_fire_sets_off_what_is_out` (`arsenal.rs`) | Pass |
| Unit tests `an_enemys_projectile_hits_the_player_and_a_teammates_passes`, `a_creature_spits_at_its_enemy_and_only_then`, `a_script_lobs_a_projectile_that_falls_and_it_goes_off_when_it_is_due`, `a_projectile_with_health_can_be_shot_down_and_one_without_cannot`, `a_mouth_through_a_shut_door_spits_at_the_door` (`src/arena/script/acting/clip_events.rs`) | Pass |
