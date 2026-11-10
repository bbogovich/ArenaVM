# Player arsenal and items

What the player carries and fires, what they pick up (golden starships included), and the wall
terminals that heal, recharge or rearm them. Everything is read from the game's own weapon, item and terminal definitions.
Plan phase: [7 Game](../implementation-plan/phase-7-game.md). Files:
`src/arena/script/arsenal.rs`, and `src/arena/script/fx.rs` for what weapons, projectiles and
explosions show and sound like (since `17f8def` and `b03b4dd`).

## Architecture Overview

### Weapons

A weapon definition (TIKI) has firing modes (`modeset` lines): `MODE1` (primary), `MODE2`
(alternate) and, since `41bf7d0`, `MODE3`, the phaser's weak beam when it is out of ammunition.
`read_weapon` parses each into a `Mode`: projectile path or bullet, ammunition pool name, rounds
per shot, clip size, starting ammunition, range, spread, damage, regeneration, means of death,
melee, `loopfire` (the clip keeps going while held) and `maxchargetime` (held to charge). A weapon
with no firing mode is a tool (the tricorder). `hasmodes` gives the tricorder's view modes
(`PlayerWeapon::view_modes`, since `ca3e78e`).

Ammunition lives in named pools (`Arsenal::ammo`) shared between weapons; each weapon keeps its
own clip (`Arsenal::clips`). Pools are capped at `MAX_AMMO` = 400, a provisional figure: the
definitions say what a weapon uses, not how much a pool holds.

### Firing

```mermaid
sequenceDiagram
    participant L as game loop
    participant A as arsenal
    participant V as viewmodel (hands)
    participant F as fx
    participant W as World
    L->>A: pull_trigger(mode) while the button is held (sets held)
    alt loopfire mode
        A->>V: play the firing clip, looping, until let go (firing)
    else charge mode
        A->>V: charge, charge_idle; fire on release (release_charge)
    else other
        A->>V: play the firing clip once, pay
    end
    V-->>A: clip event "shoot [MODEn]" (or at once if the clip has none)
    A->>A: shoot: loopfire pays here, can't pay → dry
    alt bullet
        A->>W: trace from the eye: first wall or hurtable entity
        A->>F: Fx::shot (from, to, hit) for the clip's beams and impacts
        A->>W: hurt_at(target, damage, means)
    else projectile
        A->>W: launch → Flying (fx::launch: trail emitters)
        W->>F: tick_flying: hit → fx::mark, fx::burst (sound, debris)
    end
    V-->>F: clip effect events → fx::clip_event
    L->>A: tick_view: putaway / raise, dry, release, idle, view mode
```

The hands play the weapon's own clips: `putaway` before the next weapon's `raise`, ready at
`raise`'s `ready` event, `reload_normal` (also from the reload key, `reload_view`), `charge` and
`charge_idle`, `anim` hand-ons, and the no-ammunition clips. `Arsenal::held`, `firing`,
`charging`, `lowering` and `dry` carry the state between `pull_trigger`, `shoot` and `tick_view`.
Feature page: [weapon animations](../features/weapon-animations.md).

### Effects and sounds

`src/arena/script/fx.rs` runs what a weapon's, projectile's or explosion's definition plays: the
`( ... )` blocks on clip events and the emitters set up in `init { client { } }`
(`fx::read_spawn` → `Spawn`), as sprites and beams kept in `World::fx` (`Fx`), moved by `fx::tick`
and listed by `fx::draws` for `Scene::draw_effects`. A character's shot runs the start of its
weapon's firing clip (`fx::weapon_fire`); a line is drawn only if that shows nothing. Sounds go
through `fx::sound_event` and `fx::alias` (numbered aliases). Feature pages:
[weapon effects](../features/weapon-effects.md), [weapon sounds](../features/weapon-sounds.md).

### Tricorder view modes

The tricorder's alternate fire clip sends `changemode`, and `change_view_mode` moves
`World::view_mode` through the tricorder's `hasmodes` that the scripts made available
(`World::view_modes`), then back to none. `tick_view` clears the mode when the tricorder is put
away. Feature page: [tricorder view modes](../features/tricorder-view-modes.md).

### Items and terminals

```mermaid
flowchart LR
    E["map entity"] --> M["entity_model → TIKI"]
    M --> PO["pickup_of (once per path): classname,<br/>amount, name, snd_pickup alias → Pickup"]
    PO --> PK{"item class (models::is_item_class),<br/>or Pickup::Secret under any class?"}
    PK -->|yes| TP["tick_pickups: within 52 units,<br/>only if there's room"]
    TP --> SE["Pickup::Secret → World::secrets"]
    M --> DI["dispenser_of: classname Dispenser,<br/>dispenser_type, subtype, maxamount, rate,<br/>regenrate, instant, soundname"]
    DI --> TD["tick_dispensers: refill while idle;<br/>Use within 96 units starts it; gives rate × dt"]
```

| Pickup | Effect |
|---|---|
| `Ammo(pool, amount)` | Adds to the pool, up to 400; not taken if the pool is full |
| `Health(amount)` | Up to 100 |
| `Armor(amount)` | Up to 100; the classes `Armor`, `ArmorEntity`, `ShieldArmor` and, since `ff7879c`, `BasicArmor` (the shields) |
| `Weapon(path)` | Gives the weapon |
| `Secret` | `classname SecretItem` (golden starships), since `1bedc2a`: always taken, recorded in `World::secrets` as `map x y z` |

Armour takes harm first (`Arsenal::absorb`). A terminal gives health, armour or, since
`e26a6f3`, ammunition to the pool its `dispenser_subtype` names (keeping part rounds in
`Dispenser::owed`), and `dispenser_regenrate` refills it while idle. Feature pages:
[pickups](../features/pickups.md), [dispensers](../features/dispensers.md),
[secrets](../features/secrets.md).

### Commands to `$player`

`player_command` handles script commands aimed at the player entity before any other handling:
`give` (a weapon), `use` (select one), `take`, and others listed in the source. It returns `None`
for anything else.

## Key Symbols

| Symbol | Role |
|---|---|
| `Arsenal` | Weapons, current, ammo pools, clips, armour, flags (`no_damage`, `immobile`), viewmodel entity, eye and aim, shots and hits; hands' state `held`, `firing`, `charging`, `lowering`, `dry` |
| `PlayerWeapon`, `Mode` | A weapon, its three modes (`MODE3`: no-ammunition beam) and view modes; `Mode::loopfire`, `max_charge` |
| `read_weapon`, `give_weapon`, `weapon_path` | Weapon definitions to `PlayerWeapon` |
| `Arsenal::give`, `select`, `cycle`, `loaded`, `reload`, `absorb` | Inventory operations |
| `pull_trigger`, `shoot`, `trace`, `ray_box` | Firing and hit tests; `shoot` takes the mode a clip's `shoot MODEn` names |
| `release_charge`, `reload_view`, `play_view`, `view_shoots`, `clip_hands_on` | Charged shots; reloading with the hands' clip; playing the hands' clips |
| `change_view_mode` | The tricorder's `changemode`: next usable view mode, then none |
| `Round`, `read_round`, `Flying`, `launch`, `tick_flying` | Projectiles; `Round::explosion` and `Round::mark`, `Flying::id` and `Flying::shown` for their effects |
| `tick_view` | Hands on screen: put away, raise, idle, dry, release; ends a view mode |
| `fx::Fx`, `fx::Shot` | Effects and emitters alive; the last shot, for the clip's effects |
| `fx::clip_event`, `weapon_fire`, `launch`, `burst`, `mark`, `tick`, `draws` | Effects of clip events, characters' shots, projectiles, explosions and marks; each step; what to draw |
| `fx::read_spawn`, `Spawn` | A `( ... )` block's settings |
| `fx::sound_event`, `alias`, `model`, `model_path` | Clip sounds; numbered aliases; definitions read once |
| `Pickup`, `pickup_of`, `tick_pickups` | Items; `Pickup::Secret` for collectibles (since `1bedc2a`) |
| `Dispenser`, `dispenser_of`, `tick_dispensers` | Terminals: `kind`, `subtype`, `left`, `most`, `rate`, `regen`, `instant`, `sound`, `running`, `owed` |
| `player_command` | Script commands to `$player` |
| `MAX_AMMO` | Provisional pool size (400) |

## API Reference

```rust
pub fn give_weapon(world: &mut World, assets: &mut Assets, name: &str);
pub fn pull_trigger(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize);
pub fn shoot(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, named: Option<&str>);  // named: "MODE1".."MODE3"
pub fn reload_view(world: &mut World, assets: &mut Assets) -> bool;   // false: nothing to reload
pub fn change_view_mode(world: &mut World);
pub fn tick_view(world: &mut World, assets: &mut Assets, dt: f32, show: bool);
pub fn tick_flying(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, dt: f32);
pub fn trace(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, skip: usize)
    -> (f32, Option<usize>);
pub enum Pickup { Ammo(String, i32), Health(f32), Armor(f32), Weapon(String), Secret }
pub fn pickup_of(assets: &mut Assets, path: &str) -> Option<(Pickup, String)>;   // (what, pickup sound)
pub fn tick_pickups(world: &mut World, assets: &mut Assets);
#[derive(Default)]
pub struct Dispenser { pub kind: String, pub subtype: String, pub left: f32, pub most: f32,
                       pub rate: f32, pub regen: f32, pub instant: bool, pub sound: String,
                       pub running: bool, pub owed: f32 }
pub fn dispenser_of(assets: &mut Assets, path: &str) -> Option<Dispenser>;
pub fn tick_dispensers(world: &mut World, using: bool, held: bool, dt: f32);
pub fn player_command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply>;
// fx.rs
pub fn clip_event(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize,
                  actor: &Actor, event: &ClipEvent) -> bool;          // false: not an effect event
pub fn weapon_fire(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, weapon: usize,
                   from: Vec3, to: Vec3, hit: bool) -> bool;           // true: something showed
pub fn launch(world: &mut World, assets: &mut Assets, path: &str, id: u64, at: Vec3, direction: Vec3) -> bool;
pub fn burst(world: &mut World, assets: &mut Assets, path: &str, at: Vec3, normal: Vec3);
pub fn mark(world: &mut World, shader: &str, radius: f32, at: Vec3, normal: Vec3);
pub fn tick(world: &mut World, solid: Option<&Solid>, dt: f32);
pub fn draws(world: &World) -> (Vec<Draw>, Vec<Draw>);               // in the world, over the hands
pub fn sound_event(world: &mut World, aliases: &BTreeMap<String, Vec<String>>, event: &ClipEvent, at: Vec3);
pub fn alias(aliases: &BTreeMap<String, Vec<String>>, name: &str) -> Option<String>;
pub fn read_spawn(world: &mut World, assets: &mut Assets, block: &[Vec<String>]) -> Spawn;
pub fn model_path(path: &str) -> String;                              // models/ in front if missing
pub struct Draw { pub shader: String, pub shape: Shape, pub color: [u8; 4] }
pub enum Shape {
    Sprite { center: Vec3, scale: f32, absolute: bool, roll: f32, facing: Option<Vec3> },
    Beam { from: Vec3, to: Vec3, width: f32 },
}
```

## Debugging

| Symptom | Check |
|---|---|
| Does firing reach a kill? | `--arena-fight-check <map>` (compression rifle, nearest enemy): shots, hits, enemies dead, clip, player health. |
| Start a hand test armed | `ARENAVM_GIVE=<weapon .tik>[,<weapon .tik>…] ARENAVM_FIRE=1 arenavm --data <discs> --map <map>`; `ARENAVM_FIRE=2` holds the alternate fire, `ARENAVM_FIRE_AT=<s>` from then; `ARENAVM_SWITCH=<s>` changes to the next weapon; `ARENAVM_GOD=1` takes no harm |
| Which clip are the hands in? | `ARENAVM_TRACE_WEAPON=1` prints `weapon <time> <hands> clip <clip> loaded <n> view mode <mode> of <available>` each time the clip changes. |
| Which sound played? | `ARENAVM_TRACE_SOUND=1` prints `sound <time> <path> at <x y z>` for each effect sound (and `dialog` and `loop` lines since `051c2d7` and `360c147`). |
| A shot shows as a line or a ball | Its weapon's firing clip (characters) or its projectile's definition showed nothing: `fx::weapon_fire` or `Flying::shown` was false. |
| An effect is a grey square or missing | `Scene::effect_layers` holds `None` for a shader with no image; a `.tik` temporary model draws in its first surface's shader. |
| Hands stuck, or won't fire | `pull_trigger` waits while `firing`, `charging`, `lowering` or before `ready_at`; check the trace for the clip. |
| Where are the terminals? | `ARENAVM_TRACE=volumes` with `--arena-path-check` lists every dispenser with its settings. |
| Did a pickup or terminal give anything? | The last line of a `--frames` run prints health, armour and the ammunition pools (since `ff7879c`, `e26a6f3`); `ARENAVM_TRACE_SOUND=1` shows each pickup sound. |
| An item is never picked up | Its definition's `classname` must be in `pickup_of`'s table; an unknown class (as `BasicArmor` was before `ff7879c`) is not an item. |
| Weapon details missing | Not done: charge time changing the shot, spread patterns on multi-shot weapons, zoom, knockback, `changeidle`; dynamic lights, swipes, beam segments; projectile models (grenades, torpedoes); the tricorder's scan, radar and screen skins; skill level not applied (known gaps). |
