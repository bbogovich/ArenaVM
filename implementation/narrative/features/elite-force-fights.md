# Elite Force's fights

## What

The first Elite Force's characters notice whom their side is against, go after them, attack with what
they carry, feel pain and die. The player dies too, and goes back to the last save. Sides, senses,
weapons and their figures, with what is assumed, are in the engine's `docs/games/ef/README.md`.

Items: R-EF-008 (issues #44, #80, #81).

## How

```mermaid
flowchart LR
    L["NPCs.cfg, map flags,<br/>level scripts"] -->|fighting::fight, give, set| F["State::fight"]
    N["shots, steps, blasts"] -->|fighters::hear| F
    F -->|fighters::tick| T{"each figure"}
    T -->|look| E["its enemy"]
    T -->|pursue| W["Walk, by waypoints"]
    T -->|act| H["World::hurt_at, or a Round"]
    H -->|harm| F
    T -->|Told| S["anger, attack, pain<br/>and death scripts"]
```

1. **A `Fight`** on a figure's `State` is what the game gives it: senses, aim, aggression, stance, weapon
   (`Arm`), shield. Its `Mind` is what it is at just now. Both go into a saved game, so the dead stay
   dead and a chase goes on. A figure without one is only scenery.
2. **Looking.** Each looks round every 0.15 s for the nearest foe within reach, angle and sight. A noise adds
   to its alarm; enough of it, or being hit, makes an enemy of who made it.
3. **Stance.** `Quiet` ones look for nobody, `Stands` fights from where it is, `Chases` goes after its enemy.
   The game maps the scripts' behaviour states to these three.
4. **Pursuit** is a `Walk` marked as one: it tries fewer waypoints, gives up sooner, and never jumps to its goal.
   One plan is made per tick for the whole level, which keeps many chasers cheap. A walk a script asked
   for is left alone. Waypoints the map joins (`target` to `target4`) count as joined without a trace
   (`figures::ways`). Only one nearer the goal holds another up. That one squeezes past, except within
   160 units of the goal (`CROWD`), where it waits its turn.
5. **Attacking.** A ray or a blow ends in `World::hurt_at`; a shot is a `Round` of the shared arsenal under
   `ext_data/weapons.dat#<name>/foe`.
6. **What is told.** `Told` things reach the game through `World::stage`, and `level.rs` starts the script.
7. **Shields.** `World::stage.adapted` counts hits by weapon for the whole level. Weapons in `Shield::never` never teach it: the infinity modulator, for the Borg (#45).
8. **The skill.** `by_skill.rs` holds every figure that differs by skill, a row of three each. `Cast::skill` is the
   level's skill as a character comes in; its arm, `Winces` (how often pain stops it), `Fight::turns` (how often it turns on
   the player) and run speed are set by it then. Weapons whose shots differ have a `Round` for each skill, the middle one
   under the old name, so older saves still find theirs. `by_skill::arm_turrets` does the same for the level's turrets.
9. **A shot that goes after someone** has `Round::pursues`: `homing::pursue` turns it toward its shooter's enemy.
10. **The player's side** is kept in keys of the player's entity, so scripts can change it and saves keep it.
11. **Places.** A `Fight` with a `Cover` uses the map's `point_combat` entities: `cover::step` runs before `pursue` and says
    whether it has seen to this figure. `Doing` is what it is at (`Fights`, `ToHide`, `Hides`, `ToShoot`, `Hunts`), `point` the
    place it has, which `choose` gives to nobody else. The dead, and those with nobody to fight, have none.
12. **Spreading.** `spreading::place` gives one that finds a friend before it on its side of the enemy a goal on another side.
13. **Leaders.** `leaders::set` keeps `State::leader` and turns it into `State::follows` while the behaviour asks for it, so
    [following](elite-force-characters.md) does the walking; `State::keeps` is the distance.
14. **Leaving.** `leaving::tick` takes out those marked `State::leaves`, once neither the player's eye nor the camera may see
    their area (`Areas::may_see`, by the map's visibility).
15. **The last of a place.** Who a place brings sets off its `npc_target` on falling. The last one it brings
    carries the place's `closetarget` instead, which is how a level knows that a wave is over
    (`level/bringing.rs`; R-EF-008.C4; `0x2009c724` in the game's DLL).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/fighters.rs` | `Fight`, `Mind`, `Arm`, `Attack`, `Shield`, `Stance`, `hostile`, `tick`, `look`, `pursue`, `act`, `hear`, `harm`, `report` |
| `src/games/ef1/fighting.rs` | `carries`, `arm`, `round`, `fight`, `stance`, `give`, `set`, `set_player` |
| `src/games/ef1/by_skill.rs` | `harm`, `speed`, `pause`, `winces`, `turns`, `hurry`, `arm_turrets` |
| `src/arena/script/homing.rs` | `pursue` |
| `src/arena/script/cover.rs` | `Cover`, `Doing`, `step`, `choose`, `has_taken` |
| `src/arena/script/spreading.rs` | `place` |
| `src/arena/script/leaving.rs` | `tick` |
| `src/games/ef1/leaders.rs` | `set` |
| `src/games/ef1/level.rs` | what is told, to scripts |
| `src/games/ef1/level/bringing.rs` | `closetarget` |
| `src/arena/viewer/saves.rs` | `may_begin_again` |

## Why

- **Beside the actors of the skeletal games, not in them.** Those fight through state machines in their
  data, which this game doesn't have. Noise, aim points, rounds and harm are the shared ones; Elite Force II's
  actors keep their own path unchanged.
- **One choice of a place per tick.** It shares the turn with the plan of a pursuit, so a room full of fighters
  costs no more than one trace of a few places at a time.

## Not done

Medics who heal, and the kneeling of the foremost behind cover.

## Checked by

Unit tests in `fighters_tests.rs`, `fighting_tests.rs`, `by_skill_tests.rs`, `fights_tests.rs`, `cover_tests.rs`,
`spreading_tests.rs`, `leaving.rs` and `leaders.rs`; the drives `fight-*.drive` and `cover.drive`
in `scripts/drives/ef/`. `report 30` in a drive lists who fights whom, and from which place.
