# Skies and sky cameras

## What

Since `481551e`, Elite Force II's outdoor skies are drawn as the game builds them: a small room
elsewhere in the map, seen from a sky camera, appears wherever the map draws its sky-portal
surfaces. The camera is the one the level script chooses, and the script can switch it during the
level (from a planet view to a star dome, for example). The models and characters standing in
the sky room are drawn with it, not only its brushes. `$world.farplane` and `farplane_color` give
the level distance fog and the colour beyond it.

!!! note "Some maps have no sky in their data"
    secret1's sky room is a fog-coloured box by design, and secret2 has no sky at all, only black
    brushes. Both now show the farplane colour fading in with distance. A missing sky on these
    maps is the data, not a fault.

Since `4f1812b` `$world.farplane(0)` also turns the distance fog off.

## How

1. **No far boxes.** Elite Force II has no `skyParms` far boxes (its one such shader names
   none). Its outdoor maps draw `textures/common/skyportal`, a `portalsky` material, and the
   script names the sky camera with `$<name>.rendereffects("+skyorigin")`, or the map places a
   `script_skyorigin`.
2. **The script chooses.** `rendereffects` in `commands/level.rs` sets `World::sky_origin` to the
   entity on `+skyorigin`, and clears it on `-skyorigin` if that entity holds it. Any other
   render effect is counted in `World::deferred` (later work).
3. **The world answers.** `World::sky_view()` gives the chosen entity's origin, or, until a script
   chooses, the first `script_skyorigin`'s, together with the renderer id of what that entity
   draws (its marker brush), which is left out of the sky.
4. **The loop hands it on.** Each frame `run` passes `sky_view()` to `Scene::set_sky_view`. While
   the world has none, the scene keeps the camera `sky::origin` found by scanning the script when
   the map loaded (which gives none when a script names two, as m11l1a does).
5. **The sky pass.** `Scene::draw` draws the sky room's world faces from the sky camera's cluster,
   as before, then the entities in the sky room (`Scene::sky_entities`): inline models, placed
   models and characters, each tested against the sky camera's visibility where it really
   stands, then moved into the sky view by the sky transform. Opaque ones go first; transparent
   ones are drawn with depth read-only. The marker brush is skipped. On Alice `sky_entities` is
   empty and its own sky path is unchanged.
6. **Farplane fog.** `farplane <distance>` and `farplane_color <r g b>` on `$world` set
   `World::farplane`. When the distance is above 0, `run` sets the scene's distance fog
   (`Atmosphere::distance` = colour and distance) and clears the screen to the colour instead of
   black. The sky pass uses a plain atmosphere, so the sky room isn't fogged.
7. **Saves.** `Save::sky_origin` (by place in the entity list) and `Save::farplane` are kept;
   both default for older saves and are applied only when set.

```mermaid
flowchart TD
    S["rendereffects +skyorigin"] --> W["World::sky_origin"]
    SO["script_skyorigin in the map"] --> V
    W --> V["World::sky_view() → origin, marker id"]
    V --> L["run: Scene::set_sky_view"]
    LT["sky::origin (script scanned at load)"] -.->|"until the world has one"| SC
    L --> SC["Scene sky pass"]
    SC --> F["sky room faces (sky camera's cluster)"]
    SC --> E["sky_entities: inline, placed, characters<br/>PVS where they stand; marker skipped"]
    FP["$world.farplane, farplane_color"] --> WF["World::farplane"]
    WF --> A["Atmosphere::distance; clear colour"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::sky_origin`, `World::farplane`, `World::sky_view`; `rendereffects`, `farplane`, `farplane_color` in `commands/level.rs` |
| `src/arena/viewer/draw.rs` | Farplane fog and clear colour, `set_sky_view`, in `run` |
| `src/render/frame.rs` | `Scene::set_sky_view`, `Scene::sky_entities`, `Scene::sky_marker`; the sky pass in `Scene::draw` |
| `src/sky.rs` (inherited) | `sky::origin`: the load-time scan |
| `src/arena/script/savestate.rs` | `Save::sky_origin`, `Save::farplane`; `capture`, `apply` |
| `src/environment.rs` | `Atmosphere::distance` |

## Why

- **The script owns the sky.** In Elite Force II the sky camera is a script decision, often made
  more than once per level. A single scan at load can't follow a switch, and gives nothing when a
  script names two cameras.
- **A sky is more than brushes.** The dome and planet models are script-controlled entities, so
  drawing only the sky room's world faces left them out.
- **Visibility where they stand.** Entities are tested against the sky camera's PVS at their real
  position, then moved, so the sky pass draws only what that camera could see.
- **Farplane colour as the clear colour.** Beyond the fog distance the level shows the fog colour;
  on maps whose sky is a fog-coloured box or black brushes, that is what the game data gives.

## How to test

| Test | Expect |
|---|---|
| `arenavm --data <discs> --map secret1 --frames N --capture out.png` | Distance fogged; the sky the fog colour |
| The same with `secret2` | Fogged distance, a green-grey sky |
| The same with `m11l1a`, past the script's switch | The planet and star dome |
| The same with `m8l1a` | Its sky drawn (one of the captures `481551e` was checked with) |
| `scripts/check.sh` with `ARENAVM_ALICE` set | Passes; Alice's skies unchanged (validate-all) |

There is no unit test for the sky camera or farplane; `481551e` was checked with captures and the
gate.

Known gaps (`KNOWN_ISSUES.md`): `skyalpha` and other render effects aren't run; the sky room
isn't fogged; maps that hide the sky behind `textures/common/sky` with no sky camera (m5l1a's
opening) show black there.
