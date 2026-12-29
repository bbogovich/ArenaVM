# Models

How a model definition (TIKI) becomes something drawn, posed and animated. Plan phase:
[2 Models](../implementation-plan/phase-2-models.md); live skeletons came in
[6 Actors](../implementation-plan/phase-6-actors.md). Files:

| File | Role |
|---|---|
| `src/arena/models.rs` | The full TIKI dialect: `$include`, `$define`, `texturepath`, block comments; which TIKI an entity draws; skeletons with surface replacements; vertex clips |
| `src/skeletal.rs` | SKL skeletal meshes (versions 2 to 4) and SKAN animations (2 and 3 for Alice, 4 for EF2, which names its bones) |
| `src/tan.rs` | TAN version 2 vertex-animated meshes (the same in Alice and EF2) |
| `src/arena/actors/rig.rs` | A character as data: skeleton, clips with events, `.skm` morph targets, expressions, aliases, spawn commands |
| `src/parts.rs`, `src/parts/md3.rs`, `src/parts/mdr.rs` | Models made of rigid parts joined at tags: MD3 and MDR, skins, clip lists, assemblies, their census (since issue #8) |
| `src/render/parts.rs`, `src/light_grid.rs` | Drawing them, in the light the map keeps for what isn't part of it (since issue #8) |
| `src/arena/gameplay.rs` | Gameplay databases (`global/*.gdb`): the objects a definition's `archetype` names (since `2c54ed7`) |

`skeletal.rs`'s module comment still says "version 2 and 3"; the code accepts SKL 2 to 4 and has a
separate `Animation::parse_named` for SKAN 4.

**Items.** Realizes parts of A-GEN-002 (model readers) and A-GEN-007 (characters); implements R-EF-003.

## Architecture Overview

### Which model an entity draws

`models::entity_model` uses the entity's `model` key when it names a `.tik` (an inline `*N` model
is the map's, not a TIKI). Otherwise it looks the `classname` up in `models::class_index`, built
from the `/*QUAKED <class> ...*/` comments the data's TIKI files carry for their map editor. An
entity with `make_static 1` was already merged into the world by the map compiler
(`baked_into_map`) and is not drawn again.

### Paths from inside `models/`

Scripts and spawners name models from inside `models/` (`item/…tik`), while definitions are read
by their full path. Since `09d4e3d` a spawner's `modelname` gets `models/` put in front when it
lacks it (`acting::spawn_from`, backslashes turned to slashes), as does the path
`Placement::spawned` loads; `fx::model_path` already did the same for effects. Before, a spawner's
item wasn't found as a pickup, so `spawnnow` returned nothing.

### Models of rigid parts (MD3, MDR)

Since issue #8. The first Elite Force has no TIKI: its things are MD3 files, which keep every frame's vertices, and its
characters are MDR bodies, moved by bones, with an MD3 or MDR head. `parts::Model` reads both into one shape: surfaces
with texture coordinates, a box for each frame, and named tags. A tag is a place and a turn at every frame.

- A **pose** is two frames and how far between them. MD3 vertices and tags are blended in place; MDR blends its bones'
  matrices. 18 of the game's MDR files have a few normals that are no number; those vertices get only the light that
  comes from no side.
- A **skin** (`.skin`) says which material each surface wears. Without one a surface wears the material the file names.
- A **clip** is a run of frames. `clips` reads the two forms of `animation.cfg` in the data: the name first, or in the
  comment after four figures. In the second form a loop of 0 plays once, and leg clips are numbered after the torso's,
  whose frames the legs' own file lacks; `clips` takes them off.
- An **assembly** is a list of parts, each fixed to a tag of an earlier one, with a turn of its own about the tag (a head
  that looks round). `places` walks it from the first part.

`games::ef1::placed` lists the ones a map has standing (`Drawing::placements`): entities whose `model` or `model2` names
such a file, and the items of `ext_data/items.dat`, let down to the floor. A `misc_model` is counted as baked: the
map compiler has put its triangles in the world. An entity scripts can name (`targetname`) takes its transform from the
world, so it can be hidden or moved.

**Light.** `light_grid` reads the lump `IBSP` maps keep for things that aren't part of the world: for each cell of 64 by 64 by
128 units an ambient colour, a directed one and its direction. The eight cells round the middle of an assembly are
blended, leaving out those inside walls, and each vertex is shaded by its normal. A map without the lump gives full light.

```mermaid
flowchart LR
    N["name"] --> M["parts::Model<br/>md3 / mdr"]
    K[".skin"] --> P["Part: model, skin, pose"]
    M --> P
    C["animation.cfg → Clip"] -->|"pose(time)"| P
    P -->|"attach(parent, tag)"| A["Assembly"]
    A -->|"places()"| D["render/parts.rs"]
    G["light_grid"] --> D
    E["ef1::placed: entities, items.dat"] --> A
    D --> S["Scene: placed_batches, or<br/>add_parts + Drawn::pose in play"]
```

### Data flow

```mermaid
flowchart LR
    E["map entity"] --> EM["entity_model<br/>model key, or class_index (QUAKED)"]
    EM --> X["models::expand<br/>$include, $define, comments"]
    X --> P["models::parse → Parsed<br/>path, skeleton, scale, skins, animations"]
    P --> K{"mesh kind"}
    K -->|".skb/.skl"| S["skeleton_for: Skeleton::parse<br/>+ replacesurface surfaces moved<br/>onto shared bones by name"]
    K -->|".tan"| T["tan::Model::parse"]
    S --> R["Rig::load: sections()<br/>clips + events, .skm morphs,<br/>expressions, aliases, init server cmds"]
    R --> A["actors::Actor (live)"]
    S --> D["static pose (decorations)"]
    T --> V["vertex clip (play_vertex_clip)"]
    A --> SK["Actor::skin → render::Scene live handles"]
```

### Logic flow: playing a clip on a character

```mermaid
flowchart TD
    A["Actor::play(name)"] --> B["Rig::clip(name)<br/>loads on first use, cached"]
    B --> C{"file is SKAN v4?"}
    C -->|yes| D["Animation::parse_named(bones)<br/>may cover part of the skeleton"]
    C -->|"v2/3"| E["Animation::parse"]
    D & E --> F["Track: crossfade 0.2 s"]
    F --> G["Track::advance → ClipEvents<br/>(first, last, every, frame N)"]
    G --> H["Actor::skin → global pose → skinned mesh"]
```

### Surface skins in a setup block

In `setup { }`, `surface <name> shader <shader>` gives a surface its skin. A definition may name
the same surface again in the same block to give it further skins (an item's taken state, say),
used by `surface … +skin1` and the like. Since `09d4e3d`, `parse` keeps the first shader named
for a surface within one block as its default skin, and ignores later ones in that block; a later
block, such as the including file's, still overrides it. Before, the last one won, and items made
in play showed their taken skin. The further skins themselves aren't kept or used (screen skins
are a known gap).

### Solidity from the definition

A placed vertex-animated model stops the player as a box round its resting mesh, where it is
drawn: since `aa96a4e` the box includes the definition's `origin` offset (`vertex_bounds`; [collision and movement](collision-movement.md#placed-models-solidity)). Since
`df6b579`, `acting::ghost_model` first reads the definition's server init commands (the `server`
section of `rig::sections` over `expand`'s text): one that says `ghost` or `notsolid` makes the
model unsolid, whatever the map says. Effect emitters are the usual case. The answer is cached per
path for the level. The definition's `setsize` is still not used for the box.

### Head meshes (`replacesurface`)

Named EF2 characters swap in their own head mesh from another file. `skeleton_for` reads the
replacement file, whose bone list is short, and moves its weights onto the shared skeleton's bones
by name. A surface that uses a bone the target lacks is refused (it would tear when animated).
Added in 0.5.2; it fixed distorted faces.

### Gameplay databases

A definition's `archetype <name>` joins it to an object in the game's gameplay databases.
`Gameplay::load` reads every `global/*.gdb` in name order: `OBJECT <name> <category>` blocks of
`float` and `string` values and nested objects, names and keys without case, `N/A` as none, a
later object of the same name adding to and overriding the earlier. `script::start_level` keeps
it in `World::gameplay`; characters take their health and vision from it
([actors](actors.md#health-and-sight-from-the-gameplay-database)). Feature page:
[gameplay database](../features/gameplay-database.md).

Since `5940b9d` an actor weapon's definition joins the database the same way: its `archetype`
names a `Hold<archetype>` object (`HoldMercPistol` for `MercPistol`), which `brain::Hold::read`
turns into how a character fires it: clip names for aim, pre-fire, fire and post-fire, aim and
fire times (-1 as none), `ShotCount`, `spreadx`/`spready`, `InitialSpreadX` and
`SpreadMultiplier` ([enemy combat](../features/enemy-combat.md)). `acting::read_weapon` also reads
the definition's `bulletcount` and the length of the clip that carries its `shoot` event, which
sets how often the weapon can fire.

```mermaid
flowchart LR
    G[("global/*.gdb")] --> L["Gameplay::load / parse"]
    L --> O["objects: name → Object<br/>category, values, children"]
    T["TIKI archetype"] --> Q["Gameplay::object(name)"]
    W["actor weapon TIKI archetype"] -->|"Hold + archetype"| Q
    O --> Q
    Q --> N["Object::number / text / child"]
    N --> C["characters: health, visiondistance"]
    N --> H["brain::Hold (since 5940b9d)"]
```

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `class_index` | `arena/models.rs` | Entity class → TIKI path, from `/*QUAKED` comments |
| `entity_model`, `baked_into_map`, `is_item_class`, `is_live` | `arena/models.rs` | What an entity draws and how |
| `expand`, `parse`, `Parsed` | `arena/models.rs` | TIKI text to facts; last statement wins, except a surface named again in one `setup` block, which keeps its first shader (since `09d4e3d`) |
| `Placement::spawned`, `Model::load` | `decorations.rs` | A model made in play, its path read from inside `models/`; a definition's resting model, shared with the level load (since `09d4e3d`) |
| `skeleton_for` | `arena/models.rs` | Skeleton with surface replacements |
| `vertex_clip`, `vertex_bounds` | `arena/models.rs` | TAN clips for props; resting bounds (used for prop solidity) |
| `acting::ghost_model` (private) | `arena/script/acting.rs` | A definition whose server init says `ghost` or `notsolid`: no prop box (since `df6b579`) |
| `load`, `census`, `explain` | `arena/models.rs` | Load one; load all (`--arena-check`); explain one (`--arena-model`) |
| `Skeleton`, `Bone`, `Surface`, `Weight` | `skeletal.rs` | SKL mesh |
| `Animation::parse`, `parse_named`, `sample`, `duration`, `advance_distance` | `skeletal.rs` | SKAN clips |
| `Transform` | `skeletal.rs` | Rotation + translation; `blend` for crossfades |
| `tan::Model::parse` | `tan.rs` | Vertex-animated mesh |
| `Rig`, `Rig::load`, `Rig::clip` | `arena/actors/rig.rs` | Character data; clips on first use |
| `Clip`, `ClipEvent`, `When` | `arena/actors/rig.rs` | Clip with timed commands |
| `Morphs::parse` | `arena/actors/rig.rs` | `.skm` morph file: vertex ids (`-1`, untouched, kept as `u32::MAX`) and target offsets |
| `sections`, `Sections` | `arena/actors/rig.rs` | Line-based TIKI sections (clip events run to end of line); `Sections::server`, the init commands, also decides solidity since `df6b579` |
| `travel_speed` | `arena/actors/rig.rs` | How fast a clip moves its root: walking pace |
| `parts::Model`, `load`, `shapes`, `tag` | `parts.rs` | An MD3 or MDR model; its vertices and a tag's place in a pose (since issue #8) |
| `parts::Skin`, `Clip`, `clips`, `Pose` | `parts.rs` | Materials by surface; runs of frames |
| `parts::Assembly`, `attach`, `places` | `parts.rs` | Parts joined at tags |
| `Scene::add_parts`, `light_on`, `remove_parts`, `Drawn::pose` | `render/parts.rs` | An assembly drawn in play, at an entity's transform |
| `LightGrid::at`, `Light::shade` | `light_grid.rs` | The map's light at a point, on a normal |
| `games::ef1::placed::load` | `games/ef1/placed.rs` | What stands in one of Elite Force's maps; each version of a model that can change is a batch of its own, and `Version::drawn_as` gives the one that shows (issue #50) |
| `Gameplay`, `Gameplay::load`, `parse`, `object` | `arena/gameplay.rs` | Every `.gdb` under `global/`, merged by object name |
| `Object`, `Object::text`, `number`, `child` | `arena/gameplay.rs` | One object: category, values (`N/A` gives `None`), child objects |
| `brain::Hold`, `Hold::read` | `arena/script/brain.rs` | An actor weapon's `Hold<archetype>` object read for characters' fire (since `5940b9d`) |

## API Reference

```rust
// arena/models.rs
pub fn class_index(assets: &mut Assets) -> Result<BTreeMap<String, String>>;
pub fn entity_model(e: &BTreeMap<String, String>, classes: &BTreeMap<String, String>) -> Option<String>;
pub fn expand(assets: &mut Assets, path: &str) -> Result<String>;
pub fn parse(text: &str) -> Result<Parsed>;   // Parsed::skins: surface → default shader
pub fn skeleton_for(assets: &mut Assets, parsed: &Parsed, file: &str) -> Result<Skeleton>;
pub fn explain(assets: &mut Assets, path: &str) -> Result<()>;
// arena/actors/rig.rs
impl Rig {
    pub fn load(assets: &mut Assets, path: &str) -> Result<Option<Self>>;  // None: draws nothing
    pub fn clip(&self, assets: &mut Assets, name: &str) -> Option<Rc<Animation>>;
    pub fn is_actor(&self) -> bool;
}
pub fn sections(text: &str) -> Sections;   // Sections::server: Vec<(String, Vec<String>)>, the init commands
// arena/script/acting.rs
fn ghost_model(assets: &mut Assets, path: &str) -> bool;   // ghost or notsolid on spawning (df6b579)
pub fn travel_speed(animation: &Animation) -> f32;
// parts.rs (issue #8)
impl Model {
    pub fn load(assets: &mut Assets, name: &str) -> Result<Rc<Self>>;
    pub fn frames(&self) -> usize;
    pub fn shapes(&self, pose: Pose) -> Vec<Shape>;
    pub fn tag(&self, name: &str, pose: Pose) -> Option<Transform>;
}
pub fn clips(text: &str) -> BTreeMap<String, Clip>;                    // Clip::pose(seconds) -> Pose
impl Assembly {
    pub fn single(part: Part) -> Self;
    pub fn attach(&mut self, parent: usize, tag: &str, part: Part) -> Result<usize>;
    pub fn places(&self) -> Vec<Option<Transform>>;
}
// render/parts.rs
impl Scene {
    pub fn light_on(&self, assembly: &Assembly, at: Transform) -> Light;
    pub fn add_parts(&mut self, assets: &mut Assets, id: usize, assembly: &Assembly) -> Drawn;
}
impl Drawn { pub fn pose(&self, assembly: &Assembly, turned: Quat, light: &Light); }
// arena/gameplay.rs
pub struct Gameplay { pub objects: BTreeMap<String, Object> }          // by lower-case name
impl Gameplay {
    pub fn load(assets: &mut Assets) -> Self;                          // every global/*.gdb, in name order
    pub fn parse(text: &str) -> Self;
    pub fn object(&self, name: &str) -> Option<&Object>;               // quotes and case ignored
}
pub struct Object { pub category: String, pub values: BTreeMap<String, String>,
                    pub children: BTreeMap<String, Object> }
impl Object {
    pub fn text(&self, key: &str) -> Option<&str>;                     // None for N/A
    pub fn number(&self, key: &str) -> Option<f32>;
    pub fn child(&self, name: &str) -> Option<&Object>;
}
// arena/script/brain.rs (5940b9d)
impl Hold {
    pub fn read(gameplay: &Gameplay, weapon: &Weapon) -> Self;   // Hold<weapon.archetype>; none: <name>_fire once
}
```

## Debugging

| Symptom | Check |
|---|---|
| A model fails or draws nothing | `arenavm --data <discs> --arena-model <path.tik>` explains it: skeleton, scale, first clips, hidden surfaces. `--arena-check` ends with the model census. |
| Distorted or exploded face | A replacement surface's bones didn't map by name (`skeleton_for`). |
| An item shows the wrong skin (its taken state) | Is the surface named twice in one `setup` block? The first is the default since `09d4e3d`. `--arena-model <path>` lists the surfaces. |
| A spawner makes nothing, and its thread retries | Its `modelname` is read from inside `models/` since `09d4e3d`; check the path under `models/` with `--arena-model`. |
| A model blocks the way though it shouldn't (sparks, steam, glows) | Does its definition's server init say `ghost` or `notsolid`? Since `df6b579` such a model gets no prop box; before, `m1l1a`'s spark emitters blocked the hole a player crawls through. `ARENAVM_PROPS=1` lists the prop boxes made. |
| A prop is drawn twice and flickers | `make_static 1` entities must be skipped (`baked_into_map`). |
| A face never moves | Its `.skm` didn't load: `ARENAVM_TRACE_FACE` shows `shapes in rig 0`. Before `62df245` every file was refused for its `-1` entries ([lip-sync](../features/lip-sync.md)). |
| A character doesn't animate | Is it live? `is_live`: characters always; skeletal models a script can reach. Vertex-animated props switch clips with no events (known gap). |
| A figure from `gameplay.gdb` isn't used | Is the definition's `archetype` the object's name, and is the value `N/A`? Applied so far: `health` and `visiondistance`, the scan's descriptions, `SkillLevel-PlayerDamage`, and since `5940b9d` the `Hold` objects for characters' fire. |
| A character's weapon ignores its `Hold` object | The actor weapon definition's `archetype` must be the object's name without `Hold`; a clip value that is a number is ignored as a clip. `ARENAVM_TRACE_WEAPON=1` prints each character's shot. |
| Extra surfaces in exports | Exports show every surface a definition names, including variants hidden at run time (known gap). |
