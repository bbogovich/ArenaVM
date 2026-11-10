# Player arsenal and items

What the player carries and fires, what they pick up, and the wall terminals that heal or
recharge them. Everything is read from the game's own weapon, item and terminal definitions.
Plan phase: [7 Game](../implementation-plan/phase-7-game.md). File:
`src/arena/script/arsenal.rs`.

## Architecture Overview

### Weapons

A weapon definition (TIKI) has up to two firing modes (`modeset` lines): primary and alternate.
`read_weapon` parses each into a `Mode`: projectile path or bullet, ammunition pool name, rounds
per shot, clip size, starting ammunition, range, spread, damage, regeneration, means of death,
melee. A weapon with no firing mode is a tool (the tricorder).

Ammunition lives in named pools (`Arsenal::ammo`) shared between weapons; each weapon keeps its
own clip (`Arsenal::clips`). Pools are capped at `MAX_AMMO` = 400, a provisional figure: the
definitions say what a weapon uses, not how much a pool holds.

### Firing

```mermaid
sequenceDiagram
    participant L as game loop
    participant A as arsenal
    participant V as viewmodel (hands)
    participant W as World
    L->>A: pull_trigger(mode) while the button is held
    A->>V: play the firing clip
    V-->>A: clip event "shoot" (or at once if the clip has none)
    A->>A: shoot: take rounds from the clip
    alt bullet
        A->>W: trace from the eye: first wall or hurtable entity
        A->>W: hurt_at(target, damage, means)
    else projectile
        A->>W: launch → Flying; tick_flying moves it, explodes on contact
    end
    L->>A: tick_view keeps the hands in step with the weapon and view
```

### Items and terminals

```mermaid
flowchart LR
    E["map entity"] --> M["entity_model → TIKI"]
    M --> PK{"item class?<br/>(models::is_item_class)"}
    PK -->|yes| PO["pickup_of: classname, amount, name,<br/>snd_pickup alias → Pickup"]
    M --> DI["dispenser_of: classname Dispenser,<br/>dispenser_type, maxamount, rate,<br/>instant, soundname"]
    PO --> TP["tick_pickups: within 52 units,<br/>only if there's room"]
    DI --> TD["tick_dispensers: Use within 96 units<br/>starts it; gives rate × dt"]
```

| Pickup | Effect |
|---|---|
| `Ammo(pool, amount)` | Adds to the pool, up to 400; not taken if the pool is full |
| `Health(amount)` | Up to 100 |
| `Armor(amount)` | Up to 100 |
| `Weapon(path)` | Gives the weapon |

Armour takes harm first (`Arsenal::absorb`). Terminals are described on the
[dispensers](../features/dispensers.md) page.

### Commands to `$player`

`player_command` handles script commands aimed at the player entity before any other handling:
`give` (a weapon), `use` (select one), `take`, and others listed in the source. It returns `None`
for anything else.

## Key Symbols

| Symbol | Role |
|---|---|
| `Arsenal` | Weapons, current, ammo pools, clips, armour, flags (`no_damage`, `immobile`), viewmodel entity, eye and aim, shots and hits |
| `PlayerWeapon`, `Mode` | A weapon and its two modes |
| `read_weapon`, `give_weapon`, `weapon_path` | Weapon definitions to `PlayerWeapon` |
| `Arsenal::give`, `select`, `cycle`, `loaded`, `reload`, `absorb` | Inventory operations |
| `pull_trigger`, `shoot`, `trace`, `ray_box` | Firing and hit tests |
| `Round`, `read_round`, `Flying`, `launch`, `tick_flying` | Projectiles |
| `tick_view` | Hands on screen |
| `Pickup`, `pickup_of`, `tick_pickups` | Items |
| `Dispenser`, `dispenser_of`, `tick_dispensers` | Terminals |
| `player_command` | Script commands to `$player` |
| `MAX_AMMO` | Provisional pool size (400) |

## API Reference

```rust
pub fn give_weapon(world: &mut World, assets: &mut Assets, name: &str);
pub fn pull_trigger(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize);
pub fn tick_view(world: &mut World, assets: &mut Assets, dt: f32, show: bool);
pub fn trace(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, skip: usize)
    -> (f32, Option<usize>);
pub fn tick_pickups(world: &mut World, assets: &mut Assets);
pub fn tick_dispensers(world: &mut World, using: bool, held: bool, dt: f32);
pub fn player_command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply>;
```

## Debugging

| Symptom | Check |
|---|---|
| Does firing reach a kill? | `--arena-fight-check <map>` (compression rifle, nearest enemy): shots, hits, enemies dead, clip, player health. |
| Start a hand test armed | `ARENAVM_GIVE=<weapon .tik> ARENAVM_FIRE=1 arenavm --data <discs> --map <map>` |
| Where are the terminals? | `ARENAVM_TRACE=volumes` with `--arena-path-check` lists every dispenser with its settings. |
| Weapon details missing | Not done: charge-up, spread patterns on multi-shot weapons, zoom, tricorder view modes, muzzle flashes, impact effects, knockback; skill level not applied (known gaps). |
