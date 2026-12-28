# Falling damage

## What

A hard landing costs health and plays the player model's landing sound. With Elite Force II's
profile: 10 health above 775 units a second downward, 5 above 633. Alice has none on this path
(Looking Glass handles Alice's own).

## How

1. `Player::tick` counts each landing (`landings`) and keeps the downward speed at that moment
   (`landing_speed`, halved in water).
2. After each fixed-step advance the game loop compares `landings` with the previous count. On a
   new landing (and not while frozen by a scene), it takes the first entry in
   `profile.hard_landing` whose speed the landing exceeds, hardest first.
3. It hurts the player with means `"falling"` (`World::hurt_at`) and says `sndland` from the
   player's model (`PlayerVoice::say`). Any harm also gets a pain cry, at most every 0.6 s.

## Where

| File | Symbols |
|---|---|
| `src/games/mod.rs` | `QUAKE3_LANDING`, `Profile::hard_landing` |
| `src/movement.rs` | `Player::landings`, `Player::landing_speed` |
| `src/arena/viewer/player.rs` | Landing check in `run`, `PlayerVoice` |
| `src/arena/script/acting/harm.rs` | `World::hurt_at` |
| `src/arena/script/mod.rs` | `path_check` prints the hardest landing and its cost |

## Why

- **Quake 3's rule, assumed.** Quake 3 hurts a landing whose speed squared over 10,000 passes 60
  or 40, which is about 775 and 633 units a second. EF2's data has no setting for it; its own
  numbers are in the executable, which is never read. The values are a profile entry so they can
  be replaced when measured.
- **Not scaled by the skill level** (since `33c204b`, **assumed**): `World::hurt_at` scales
  other harm to the player by the skill level but leaves falls alone, as it leaves them past
  armour ([skill levels](skill-levels.md)).
- **Damage outside `movement.rs`.** The body reports the landing; the game decides what it costs,
  so Alice's movement is unaffected.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --arena-path-check "<map> x y z dx dy walk"` off a ledge | "hardest landing N units a second: D damage" |
| Unit test `landing_preserves_impact_for_damage_once_then_stops` (`src/games/alice/checks/shared_tests.rs`) | The landing speed is reported once |
| Hand test: jump off a high place | Health drops, landing sound plays |
