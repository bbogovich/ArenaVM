# Player arsenal and items

What the player carries and fires, what they pick up (golden starships included), and the wall
terminals that heal, recharge or rearm them. Everything is read from the game's own weapon, item and terminal definitions.
Plan phase: [7 Game](../implementation-plan/phase-7-game.md). Files:
`src/arena/script/arsenal.rs`, and `src/arena/script/fx.rs` for what weapons, projectiles and
explosions show and sound like (since `17f8def` and `b03b4dd`).

**Items.** Realizes A-GEN-007 (weapons, items and the gameplay database).

A game whose weapons are not described by definitions does this work itself, through `Rules::arms`
([Elite Force's weapons](../features/elite-force-weapons.md)).

## Architecture Overview

### Weapons

A weapon definition (TIKI) has firing modes (`modeset` lines): `MODE1` (primary), `MODE2`
(alternate) and, since `41bf7d0`, `MODE3`, the phaser's weak beam when it is out of ammunition.
`read_weapon` parses each into a `Mode`: projectile path or bullet, ammunition pool name, rounds
per shot, clip size, starting ammunition, range, spread, damage, regeneration, means of death,
melee, `loopfire` (the clip keeps going while held) and `maxchargetime` (held to charge). A weapon
with no firing mode is a tool (the tricorder). `hasmodes` gives the tricorder's view modes
(`PlayerWeapon::view_modes`, since `ca3e78e`), and `hasscanner` marks a weapon whose fire scans
(`PlayerWeapon::scanner`, since `425d449`). Since `cda5733` four more lines are read for the
zoom: `setzoomfov` (`zoom_fov`), `setstartzoom` and `setendzoom` (`zoom_range`: widest,
narrowest) and `setzoomtime` (`zoom_time`). Since `cb55b46`, `regenammo <amount> <seconds>`
sets the first mode's regeneration to amount over seconds (the phaser: 3 every 0.05 s, with
`regenonlywhenidle`), so its ammunition refills while it isn't fired; before, it was never read
and the phaser stayed dry in `m4l1a`'s fights (it went from 10 back to 400 between fights after).
`regentime` in `gameplay.gdb` isn't read. Since `6eead51` `typeName` is read too
(`PlayerWeapon::type_name`, lower-cased): the Voyager and STX tricorders and the Romulan datapad
are all `Tricorder`, the name puzzles give as their item.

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

### Aim, zoom and holster

Since `cda5733` ([aim and zoom](../features/aim-zoom.md),
[lean, holster and pause](../features/lean-holster-pause.md)):

| Piece | What it does |
|---|---|
| `Arsenal::aiming` | Set by the game loop while `+aim` is held and the player can fight |
| `Arsenal::step_zoom` | The hands' `setzoomstage a b …` event (from `apply_event`): a new list starts from none; each event moves `zoom_stage` to the next of its fields of view, then back to none (**assumed**) |
| `Arsenal::end_zoom` | The hands' `endzoom` event; also called by `tick_view` whenever the hands change |
| `Arsenal::zoom_fov` | 0 with no weapon, holstered or lowering hands; else the narrower of the weapon's `zoom_fov` while aiming and the stage's fov, clamped into `zoom_range` when it is given. Horizontal across 4:3. The game loop draws with it and shows `zoomhud`; `tick_view` hides the hands while it is above 0 |
| `Arsenal::holstered` | Turned over by `+holster` and by a script's `holster` to `$player` (`player_command`). `tick_view` wants no hands while it is set, so `putaway` plays; `pull_trigger` fires nothing; a view mode ends |
| `Arsenal::choose` | Takes out the weapon in a slot and clears `holstered`; `select`, `cycle`, the number keys and the drive's `weapon` all go through it |

```mermaid
flowchart LR
    AIM["+aim held"] --> A["Arsenal::aiming"]
    EV["hands' setzoomstage"] --> SZ["step_zoom → zoom_stage"]
    EZ["hands' endzoom; hands change"] --> E0["end_zoom"]
    A & SZ & E0 --> ZF["zoom_fov"]
    ZF --> LOOP["game loop: fov, zoomhud"]
    ZF --> HID["tick_view: hands hidden"]
    HO["+holster, $player holster"] --> H["holstered"]
    CH["choose (select, cycle, keys, drive)"] -->|clears| H
    H --> TV["tick_view: putaway / raise"]
    H --> PT["pull_trigger: no fire"]
```

### Effects and sounds

`src/arena/script/fx.rs` runs what a weapon's, projectile's or explosion's definition plays: the
`( ... )` blocks on clip events and the emitters set up in `init { client { } }`
(`fx::read_spawn` → `Spawn`), as sprites and beams kept in `World::fx` (`Fx`), moved by `fx::tick`
and listed by `fx::draws` for `Scene::draw_effects`. A character's shot runs the start of its
weapon's firing clip (`fx::weapon_fire`); a line is drawn only if that shows nothing. Sounds go
through `fx::sound_event` and `fx::alias` (numbered aliases). Feature pages:
[weapon effects](../features/weapon-effects.md), [weapon sounds](../features/weapon-sounds.md).

### Hit tests

`trace` sweeps the world from the eye, then tests each hurtable thing's box (`World::damage_bounds_of`:
its model's bounds, since `425d449` a solid placed model's collider, else 24 units round its
origin). A box met a little past where the world sweep stopped still counts: 2 units, so a prop
that stopped the sweep on its own collider is hit, or 48 for a trigger volume (**assumed**), so a
shootable volume set into a wall is hit by a shot at the wall (`ent-training3`'s cracks sit 33
units behind their rock). Nearer boxes still win. Since `3b6cc31` the world sweep is
`collision::World::shot_sweep`, which passes clip brushes that aren't solid, as do the projectile's
wall test, the beam end, the scan's first wall and characters' sight and shots
([collision and movement](collision-movement.md#shots-and-clip-brushes)).

Characters' shots use the same pieces differently (since `5940b9d`; [enemy
combat](../features/enemy-combat.md)): `brain::fire` sweeps each pellet with `shot_sweep` and
tests only its target, with `ray_box` against a box 32 wide and 92 tall about the target's feet
(**assumed**), so a pellet the spread sends past the box misses; a projectile weapon's shot goes
through `launch` like the player's. The spread is read at 0.0002 radians a unit, the scale the
player's own `bulletspread` is read at here (`shoot`).

### Tricorder view modes

The tricorder's alternate fire clip sends `changemode`, and `change_view_mode` moves
`World::view_mode` through the tricorder's `hasmodes` that the scripts made available
(`World::view_modes`), then back to none. `tick_view` clears the mode when the tricorder is put
away. Since `33c204b` both are kept in saves. Feature page:
[tricorder view modes](../features/tricorder-view-modes.md).

### Tricorder scan

Since `425d449`, while a weapon with `hasscanner` has its primary fire running, `scan_target`
finds what it is aimed at within `SCAN_RANGE` (640, **assumed**) and before the first wall: an
open puzzle first, else the nearest thing whose `archetype` has a `Description1` in the gameplay
database. A thing's box is its `setsize`, its brush model, 32 units round a placed model, or 16
round a puzzle with neither (**assumed**). The game loop keeps the answer in `World::scanned`:
`World::tick_puzzle` solves a scanned puzzle held long enough, and the loop draws the scanned
thing's descriptions (`World::scan_lines`) as captions. Feature page:
[puzzles and tricorder scanning](../features/puzzles-scanning.md).

```mermaid
flowchart LR
    W["weapon in hand: scanner,<br/>firing MODE1"] --> ST["scan_target"]
    SW["world sweep (first wall,<br/>at most 640)"] --> ST
    P["open puzzles<br/>(World::puzzle_open)"] --> ST
    A["archetype with Description1"] --> ST
    ST --> S["World::scanned"]
    S --> TP["tick_puzzle"]
    S --> C["captions (Ui::say)"]
```

Since `6eead51`, while Use is held on a puzzle, `work_puzzle` (called by the game loop each
unpaused frame) brings out the item the puzzle names (`puzzleobject_itemtouse`), found by
`Arsenal::item_slot` by weapon name or `typeName`, the one in hand first, and holds its fire, so
the tricorder's scan clips and sounds run while the puzzle is worked (**inferred**). A scan the
player's own fire started is left to the player. Feature page: [clip sounds and the tricorder's
scan](../features/clip-sounds.md).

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
`give` (a weapon), `use` (select one), `take`, `isplayeronground` (since `425d449`, from
`World::player_grounded`), `holster` (since `cda5733`: puts the weapon away or brings it out),
and others listed in the source. It returns `None` for anything else.

### Vehicles

Since `7f46d71` `useentity` to `$player` puts the player in a stationary vehicle.
`player_command` reads the named thing's model definition (its `model` key, under `models/`);
`Vehicle::from_tiki` (`script/vehicle.rs`) accepts it only when its `classname` is
`StationaryVehicle`, taking `restrictrotation`, `restrictpitch` and `setweapon` (anything else is
counted as `useentity on <path>` among the unknown commands). The weapon held is noted, the
`setweapon` weapon given and selected, and `World::vehicle` set. `World::leave_vehicle` removes the
given weapon and selects the one held before (or the first). `lock` and `unlock` on the vehicle's
entity, the view limits and getting out with Use are in `world.rs` and the game loop. Since
`1380a29` the vehicle's model turns with the view, and a definition with `disableinventory`
(`Vehicle::no_inventory`) keeps the player to the vehicle's weapon: the player's weapon keys go
through `World::player_switch_weapon`, which ignores them then; script and drive selections are
unchanged. Both are unit-tested only, not yet seen in the real loop
([turrets](../features/turrets.md)).

### Harm to the player

`World::hurt_at` (in `acting.rs`) multiplies harm to the player by the skill level's
`World::player_damage_scale` (since `33c204b`) before `Arsenal::absorb` takes armour's share;
falls are neither scaled (**assumed**) nor absorbed. Feature page:
[skill levels](../features/skill-levels.md).

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| Projectile charge, bounces, fuses and second fire | [projectiles](../features/projectiles.md) |

## Key Symbols

| Symbol | Role |
|---|---|
| `Arsenal` | Weapons, current, ammo pools, clips, armour, flags (`no_damage`, `immobile`), viewmodel entity, eye and aim, shots and hits; hands' state `held`, `firing`, `charging`, `lowering`, `dry`; since `cda5733` `holstered`, `aiming`, `zoom_stage`, `zoom_stages` |
| `PlayerWeapon`, `Mode` | A weapon, its three modes (`MODE3`: no-ammunition beam), view modes and `scanner` (`hasscanner`); since `cda5733` `zoom_fov`, `zoom_range`, `zoom_time`; `Mode::loopfire`, `max_charge` |
| `Arsenal::zoom_fov`, `step_zoom`, `end_zoom`, `choose` | The fov the zoom wants (0: none); a zoom stage stepped or ended; a weapon chosen, raising holstered hands (since `cda5733`) |
| `read_weapon`, `give_weapon`, `weapon_path` | Weapon definitions to `PlayerWeapon` |
| `Arsenal::give`, `select`, `cycle`, `loaded`, `reload`, `absorb` | Inventory operations |
| `pull_trigger`, `shoot`, `trace`, `ray_box` | Firing and hit tests; `shoot` takes the mode a clip's `shoot MODEn` names; `trace`'s margin past the world sweep (2, or 48 for volumes); the sweep is `shot_sweep` since `3b6cc31`; `ray_box` also tests characters' bullets against their target's box (`brain::fire`, since `5940b9d`) |
| `scan_target`, `SCAN_RANGE` | The tricorder scan's target; its reach (640, assumed); since `425d449` |
| `release_charge`, `reload_view`, `play_view`, `view_shoots`, `clip_hands_on` | Charged shots; reloading with the hands' clip; playing the hands' clips |
| `change_view_mode` | The tricorder's `changemode`: next usable view mode, then none |
| `Round`, `read_round`, `Flying`, `launch`, `tick_flying` | Projectiles, the player's and characters' (`brain::fire` launches along its spread); `Round::explosion` and `Round::mark`, `Flying::id` and `Flying::shown` for their effects |
| `tick_view` | Hands on screen: put away, raise, idle, dry, release; ends a view mode; since `cda5733` no hands while holstered, the zoom ended when the hands change, the hands hidden while zoomed |
| `fx::Fx`, `fx::Shot` | Effects and emitters alive; the last shot, for the clip's effects |
| `fx::clip_event`, `weapon_fire`, `launch`, `burst`, `mark`, `tick`, `draws` | Effects of clip events, characters' shots, projectiles, explosions and marks; each step; what to draw |
| `fx::read_spawn`, `Spawn` | A `( ... )` block's settings |
| `fx::sound_event`, `alias`, `model`, `model_path` | Clip sounds; numbered aliases; definitions read once |
| `Pickup`, `pickup_of`, `tick_pickups` | Items; `Pickup::Secret` for collectibles (since `1bedc2a`) |
| `Dispenser`, `dispenser_of`, `tick_dispensers` | Terminals: `kind`, `subtype`, `left`, `most`, `rate`, `regen`, `instant`, `sound`, `running`, `owed` |
| `player_command` | Script commands to `$player`; `useentity` since `7f46d71` |
| `Vehicle`, `Vehicle::from_tiki`, `clamp_view`, `turned` | `script/vehicle.rs`: a stationary vehicle read from its model definition; the view held within its limits (since `7f46d71`); the model's rotation for a view (since `1380a29`) |
| `World::vehicle`, `World::leave_vehicle`, `World::player_switch_weapon` | The vehicle the player is in; getting out, the held weapon back (since `7f46d71`); the player's weapon keys, ignored in a vehicle with `disableinventory` (since `1380a29`) |
| `MAX_AMMO` | Provisional pool size (400) |
| `regenammo` in `read_weapon`; `Mode::regen` | A weapon's ammunition coming back while it isn't fired (`regenammo` read since `cb55b46`) |
| `work_puzzle`, `Arsenal::item_slot`, `PlayerWeapon::type_name` | The puzzle's item brought out and scanning while Use is held (since `6eead51`) |

## API Reference

```rust
pub fn give_weapon(world: &mut World, assets: &mut Assets, name: &str);
pub fn pull_trigger(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize);
pub fn shoot(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, named: Option<&str>);  // named: "MODE1".."MODE3"
pub fn reload_view(world: &mut World, assets: &mut Assets) -> bool;   // false: nothing to reload
pub fn change_view_mode(world: &mut World);
// since cda5733
pub struct PlayerWeapon { /* … */ pub zoom_fov: f32, pub zoom_range: (f32, f32), pub zoom_time: f32 }
pub struct Arsenal { /* … */ pub holstered: bool, pub aiming: bool, zoom_stage: usize, zoom_stages: Vec<f32> }
impl Arsenal {
    pub fn choose(&mut self, slot: usize);           // also clears holstered
    pub fn zoom_fov(&self) -> f32;                   // horizontal across 4:3; 0: no zoom
    pub fn step_zoom(&mut self, stages: Vec<f32>);   // a setzoomstage event
    pub fn end_zoom(&mut self);                      // an endzoom event, or the hands changing
}
pub fn tick_view(world: &mut World, assets: &mut Assets, dt: f32, show: bool);
pub fn tick_flying(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, dt: f32);
pub fn trace(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, skip: usize)
    -> (f32, Option<usize>);
pub fn ray_box(from: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> Option<f32>;   // distance along the ray
pub fn launch(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, direction: Vec3, owner: usize);
pub const SCAN_RANGE: f32 = 640.;
pub fn scan_target(world: &World, solid: Option<&Solid>) -> Option<usize>;   // a puzzle, else an archetype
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
// script/vehicle.rs (since 7f46d71)
pub struct Vehicle { pub ent: usize, pub yaw: f32, pub yaw_limit: Option<f32>, pub pitch_limit: Option<f32>,
                     pub weapon: String, pub locked: bool, pub held_before: Option<String>,
                     pub given: Option<String>, pub no_inventory: bool }   // no_inventory: disableinventory (1380a29)
impl Vehicle {
    pub fn from_tiki(ent: usize, yaw: f32, server: &[(String, Vec<String>)]) -> Option<Self>;
    pub fn clamp_view(&self, yaw: f32, pitch: f32) -> (f32, f32);   // radians
    pub fn turned(yaw: f32, pitch: f32) -> Quat;                    // the model following the view (1380a29)
}
// script/world.rs
impl World {
    pub fn leave_vehicle(&mut self);
    pub fn player_switch_weapon(&mut self, by: i32, slot: Option<usize>);   // ignored with no_inventory (1380a29)
}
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
| The phaser stays empty | Since `cb55b46` `regenammo` refills it while it isn't fired; `ARENAVM_TRACE_WEAPON` shows `loaded <n>` as clips start. |
| Holding Use on a puzzle shows no tricorder | Since `6eead51` the item named by `puzzleobject_itemtouse` comes out; is a weapon of that name or `typeName` carried? |
| Does firing reach a kill? | `--arena-fight-check <map>` (compression rifle, nearest enemy): shots, hits, enemies dead, clip, player health. |
| Start a hand test armed | `ARENAVM_GIVE=<weapon .tik>[,<weapon .tik>…] ARENAVM_FIRE=1 arenavm --data <discs> --map <map>`; `ARENAVM_FIRE=2` holds the alternate fire, `ARENAVM_FIRE_AT=<s>` from then; `ARENAVM_SWITCH=<s>` changes to the next weapon; `ARENAVM_GOD=1` takes no harm |
| Which clip are the hands in? | `ARENAVM_TRACE_WEAPON=1` prints `weapon <time> <hands> clip <clip> loaded <n> view mode <mode> of <available>` each time the clip changes, and since `5940b9d` `npc shot <time> <id> <name> <weapon>` for each character's shot. |
| Which sound played? | `ARENAVM_TRACE_SOUND=1` prints `sound <time> <path> at <x y z>` for each effect sound (and `dialog` and `loop` lines since `051c2d7` and `360c147`). |
| A shot shows as a line or a ball | Its weapon's firing clip (characters) or its projectile's definition showed nothing: `fx::weapon_fire` or `Flying::shown` was false. |
| An effect is a grey square or missing | `Scene::effect_layers` holds `None` for a shader with no image; a `.tik` temporary model draws in its first surface's shader. |
| Hands stuck, or won't fire | `pull_trigger` waits while `firing`, `charging`, `lowering` or before `ready_at`; check the trace for the clip. |
| Where are the terminals? | `ARENAVM_TRACE=volumes` with `--arena-path-check` lists every dispenser with its settings. |
| Did a pickup or terminal give anything? | The last line of a `--frames` run prints health, armour and the ammunition pools (since `ff7879c`, `e26a6f3`); `ARENAVM_TRACE_SOUND=1` shows each pickup sound. |
| An item is never picked up | Its definition's `classname` must be in `pickup_of`'s table; an unknown class (as `BasicArmor` was before `ff7879c`) is not an item. |
| A shot passes through something it should hit | `trace` takes the nearest box the shot meets, up to 2 units past the world sweep (48 for a trigger volume). A prop with no model bounds is hit by its solid collider since `425d449`; check it is `solid`. |
| A shot stops on something nothing draws | Before `3b6cc31` clip brushes stopped shots (`m1l1a`'s power coupling 2 behind a moveclip). Now only solid brushes, inline models and bodies stop them; see [shots and clip brushes](collision-movement.md#shots-and-clip-brushes). |
| The scan shows nothing | The weapon in hand must have `hasscanner` and its primary fire must be running; the thing must be an open puzzle or have an `archetype` with `Description1`, and lie before the first wall within 640 units. `ARENAVM_DRIVE` prints `scan … on …` as the target changes. |
| Harm seems too high or low | The skill level: `skill` in `settings.cfg` (0–3) and `SkillLevel-PlayerDamage` in the gameplay database; falls are never scaled. |
| Aim doesn't zoom | Only a weapon with `setzoomfov` zooms (the sniper rifle); aim is read only while the player can fight. `ARENAVM_PRESS="1 +aim 3"` with `--capture` shows it without hands. |
| The zoom stays on, or a stage is skipped | Each `setzoomstage` event steps once; `endzoom` (the put-away clip) or a weapon change ends it. `ARENAVM_TRACE_WEAPON=1` prints each clip the hands start. |
| The hands are gone and nothing fires | `Arsenal::holstered`: press holster again, or choose a weapon. A script's `$player.holster` turns it over too. |
| Weapon details missing | Not done: charge time changing the shot, spread patterns on the player's multi-shot weapons (characters' pellets each take the hold's spread since `5940b9d`), slower turning while zoomed, knockback, `changeidle`; dynamic lights, swipes, beam segments; projectile models (grenades, torpedoes); the tricorder's radar and screen skins, and its minigames (known gaps). |
