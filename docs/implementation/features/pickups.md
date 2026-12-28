# Pickups

## What

Items lying in a level are picked up by walking over them: ammunition, health, armour (shields),
weapons, and the golden starships that count towards the game's secrets. Each gives what its own
definition says, and an item the player has no room for is left where it is. Since `ff7879c`
shields, whose definitions say `classname BasicArmor`, are picked up too; until then no shield in
the game was an item.

## How

1. **Which entities are items.** When a level's cast is placed (`acting::place_cast`), each
   entity's model definition (TIKI) is read once per path by `pickup_of` (cached in a map by
   path since `1bedc2a`). An entity becomes a pickup if its map `classname` starts `item_` or
   `weapon_` (not `item_mp…`, `models::is_item_class`), or, under any classname, if its
   definition is a secret item (the golden starships are placed under classnames of their own).
2. **What it gives.** `pickup_of` reads the definition's server-side `classname`, `amount` and
   `name`:

    | Definition's `classname` | `Pickup` | Gives |
    |---|---|---|
    | `AmmoEntity`, `Ammo` | `Ammo(pool, amount)` | That many rounds to the pool `name` names, up to `MAX_AMMO` (400) |
    | `Health`, `HealthItem` | `Health(amount)` | Health, up to 100 |
    | `Armor`, `ArmorEntity`, `ShieldArmor`, `BasicArmor` | `Armor(amount)` | Armour, up to 100 (`BasicArmor` since `ff7879c`) |
    | `Weapon` | `Weapon(path)` | The weapon (`give_weapon`) |
    | `SecretItem` | `Secret` | Counted as a secret (since `1bedc2a`; see [secrets](secrets.md)) |

    Any other class is not a pickup. The sound is the definition's `snd_pickup` alias (or its
    `aliascache snd_pickup` line).
3. **Taking it.** Each frame `tick_pickups` looks at every pickup not removed or hidden within 52
   units of the player's feet. Ammunition is taken only if the pool isn't full, health and armour
   only if below 100; weapons and secrets always. A taken item is removed and its sound plays at
   the player's feet.
4. **Armour in use.** Armour takes harm before health (`Arsenal::absorb`).

```mermaid
flowchart LR
    E["map entity"] --> M["entity_model → TIKI path"]
    M --> PO["pickup_of (once per path):<br/>classname, amount, name, snd_pickup"]
    PO --> Q{"is_item_class, or Pickup::Secret?"}
    Q -->|yes| P["Ent::pickup"]
    Q -->|no| N["a prop"]
    P --> T["tick_pickups: within 52 units,<br/>only if there's room"]
    T --> G["pool, health, armour, weapon,<br/>or World::secrets"]
    T --> S["Event::Sound(snd_pickup) at the feet"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/arsenal.rs` | `Pickup`, `pickup_of`, `tick_pickups`, `Arsenal::absorb`, `MAX_AMMO` |
| `src/arena/script/acting/bodies.rs` | `place_cast`: the per-path cache of `pickup_of` and `Ent::pickup` |
| `src/arena/models.rs` | `is_item_class`, `entity_model` |
| `src/arena/viewer/report.rs` | The `--frames` run's last line: health, armour and ammunition pools (since `ff7879c` and `e26a6f3`) |

## Why

- **From the definitions.** Every item says in its own definition what it is and how much it
  gives, so one table of classes covers every item in the game with no per-map code. A class
  missing from the table (as `BasicArmor` was) means a whole kind of item silently isn't one;
  the fix is to add the class, not the item.
- **Secrets by definition, not classname.** The golden starships' map classnames are their own,
  not `item_…`, so only their definition's `SecretItem` marks them.
- **Room checks.** Leaving an item the player can't use matches how such games usually behave
  and keeps it for later; the limits of 100 and 400 are ArenaVM's (the pool size is provisional,
  see [arsenal](../architecture/arsenal.md#weapons)).

## How to test

| Test | Expect |
|---|---|
| Unit test `a_secret_item_is_counted_once_by_where_it_was` (`src/arena/script/arsenal.rs`) | The item is removed and recorded once as `map x y z` |
| `ARENAVM_TELEPORT="1 x y z …" ARENAVM_TRACE_SOUND=1 arenavm --data <discs> --map m5l2c-drull_ruins1 --frames N`, onto each shield in turn | A pickup sound for each shield; the last line reads `armour 40` for four small shields (how `ff7879c` was checked) |
| The last line of any `--frames` run | `health <n>, armour <n>, ammunition {pool: n, …}` |
| Hand test: walk over ammunition with a full pool | It stays; with room, it is taken and its sound plays |

`ff7879c` ("Pick up shields: accept the BasicArmor item class"), after 0.8.7; in 0.8.8.
