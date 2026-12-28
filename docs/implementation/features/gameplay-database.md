# Gameplay database

## What

The game's gameplay databases (`global/*.gdb`, chiefly `global/gameplay.gdb`) are read at each
level's start. A character's model definition names an `archetype`, and the database's object of
that name now gives the character its health and how far it sees, over the definition's own
figures. Many definitions carry stale figures: the Stalker's says 40 health where its archetype
says 1800. Since `2c54ed7`; before, health came from the definition or was 100, so many enemies
were far weaker than in the original.

## How

1. **Reading.** `Gameplay::load` reads every `.gdb` file under `global/`, in name order, into
   named objects. The format, as `src/arena/gameplay.rs` reads it:

    ```text
    OBJECT <name> <category>
    {
        float <key> <number>
        string <key> <text>
        OBJECT <child> <category> { ... }
    }
    ```

    `//` comments are dropped; names and keys are matched without case; a value of `N/A` means
    none (`Object::text` and `number` give `None`). A later object of the same name, in the same
    file or a later one, adds to the earlier and overrides its keys (`Object::merge`). Nested
    objects become `Object::children`.
2. **Per level.** `script::start_level` loads it into `World::gameplay` (an `Rc<Gameplay>`)
   before the cast is placed.
3. **Applying.** `acting::give_body` takes the definition's last `archetype` (from its server
   section) and looks it up (`Gameplay::object`, quotes stripped). If the object's `health` is
   above 0 it becomes the actor's health and maximum health. For a character with a state
   machine, its `visiondistance` becomes the brain's vision range (otherwise the definition's
   `visiondistance`, else 1536 since `2fc2c6c`, the game DLL's figure; 1500 before). Since
   `2fc2c6c` that range is also capped by the level's far plane and a character sees only within
   75 degrees either side of its facing ([sight and the cone of fire](sight.md)). Map keys (`health`) and
   script commands (`health`) applied afterwards still have the last word.

```mermaid
flowchart LR
    G[("global/*.gdb")] --> L["Gameplay::load → objects<br/>(merge by name)"]
    L --> W["World::gameplay (start_level)"]
    T["TIKI: archetype <name>"] --> GB["acting::give_body"]
    W --> GB
    GB --> H["Actor::health, max_health ← health"]
    GB --> V["Brain::vision ← visiondistance"]
    MK["map key health; script health"] -->|later, overrides| H
```

Since `33c204b` the `SkillLevel-PlayerDamage` object scales the harm the player takes at the
chosen skill level ([skill levels](skill-levels.md)). Archetypes of things that aren't characters
give the tricorder scan's captions (`Description1` to `3`, since `425d449`;
[puzzles and tricorder scanning](puzzles-scanning.md)).

The characters' `fov` is used since `6423114`. Not used yet: `playerhatemodifier`, the per-damage-type `PainChance` children, the other
skill-level objects, the 14 concept-art `Secret` objects, and the weapon objects' own figures
(damage). Since `5940b9d` the `Hold<weapon archetype>` objects are read: they set how characters
aim and fire, and their spread ([enemy combat](enemy-combat.md)).

## Where

| File | Symbols |
|---|---|
| `src/arena/gameplay.rs` | `Gameplay` (`load`, `parse`, `object`), `Object` (`category`, `values`, `children`; `text`, `number`, `child`) |
| `src/arena/script/mod.rs` | `start_level` sets `World::gameplay` |
| `src/arena/script/world.rs` | `World::gameplay` |
| `src/arena/script/acting/bodies.rs`, `acting/carrying.rs` | `give_body`: archetype health and `visiondistance`; `weapon_info`, which reads an actor weapon's hold (since `5940b9d`) |
| `src/arena/script/brain.rs` | `Hold::read`: the `Hold<archetype>` object (since `5940b9d`) |

## Why

- **The database holds the tuned figures.** The definitions' `health` lines are often out of
  date; the database is where each archetype's figures live, and the aidata definitions'
  `processgameplaydata` command suggests the game applies them. That the database wins is
  **inferred**, not confirmed against the original.
- **A general reader.** The format is small and regular, so one reader of objects, values and
  children serves every later use (field of view, pain chances, item captions) without new
  parsing.
- **Weapon objects left alone.** The weapon definitions already give damage, and the database's
  weapon figures differ a little: the burst rifle's bullet does 13 in its definition and 15 in
  the database. Which one the original uses isn't known, so ArenaVM keeps the definitions' and
  does not read the weapon objects. The `Hold` objects are another matter: nothing else in the
  data says how a character fires, so they are read (`5940b9d`).

!!! note "Open: burst rifle damage, 13 or 15"
    The burst rifle's damage per bullet is 13 by its weapon definition and 15 by
    `gameplay.gdb`. ArenaVM uses 13. Which the original game applies is not established; it
    is recorded in `ARENAVM.md` on the `arenavm` branch.

## How to test

| Test | Expect |
|---|---|
| Unit test `reads_objects_children_and_later_overrides` (`src/arena/gameplay.rs`) | Category, case-insensitive keys and names, `N/A` as none, a child object's values, a later object adding `fov`, a quoted name found |
| Unit test `hold_comes_from_the_weapons_archetype` (`src/arena/script/brain.rs`) | A `HoldMercPistol` object read into a weapon's hold (since `5940b9d`) |
| `ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | Characters' health in the 5 s reports reflects their archetype |
| `--arena-fight-check <map>` on a map with a Stalker | Many more hits to kill it than before `2c54ed7` |
| `scripts/check.sh` | Passes; its training visits shoot enemies |

`2c54ed7` was checked with a temporary print over three levels: lurker 60, chewer 220, basher
500, quadruped 1625, Stalker 1800, commander 2500, Hazard Team 1000. "Read gameplay databases:
characters take health and sight from their archetype", after 0.8.7; in 0.8.8. Per-enemy
figures are in `docs/games/ef2/ENEMIES.md` on the `arenavm` branch.
