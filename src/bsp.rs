use anyhow::{bail, ensure, Context, Result};
use macroquad::prelude::{vec2, vec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct MapVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub light_uv: Vec2,
    pub color: [u8; 4],
}
#[derive(Debug)]
pub struct Shader {
    pub name: String,
    pub flags: i32,
    pub contents: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub normal: Vec3,
    pub distance: f32,
}
#[derive(Debug)]
pub struct MapBrush {
    pub sides: std::ops::Range<usize>,
    pub shader: usize,
}
#[derive(Debug)]
pub struct Surface {
    pub shader: usize,
    pub kind: i32,
    pub first_vertex: usize,
    pub vertex_count: usize,
    pub first_index: usize,
    pub index_count: usize,
    pub lightmap: i32,
    pub patch_width: usize,
    pub patch_height: usize,
}
#[derive(Debug)]
pub struct Model {
    pub min: Vec3,
    pub max: Vec3,
    pub surfaces: std::ops::Range<usize>,
    pub brushes: std::ops::Range<usize>,
}
#[derive(Debug)]
pub struct Fog {
    pub shader: String,
    pub brush: usize,
}
/// Light the map keeps apart from the rest, by named group, so that scripts can turn it up and
/// down (Elite Force II). Each surface it falls on has its own piece of the lightmaps, and one of
/// the same size for each group.
#[derive(Debug, Default)]
pub struct LightGroups {
    pub names: Vec<String>,
    /// The groups' own lightmap pages, 128 by 128 by 3.
    pub pages: Vec<u8>,
    pub patches: Vec<LightPatch>,
    /// The surfaces without a lightmap, which are lit by their vertices' colours.
    pub vertices: Vec<LightVertices>,
}
#[derive(Debug)]
pub struct LightVertices {
    pub surface: usize,
    /// Each vertex's colour without the groups' light, and then each group's.
    pub base: Vec<[u8; 3]>,
    pub lights: Vec<(usize, Vec<[u8; 3]>)>,
}
/// Light on top of light. What is too bright keeps its hue: the maps' own vertex colours are all
/// the groups' light added up this way.
pub fn add_light(base: [u8; 3], light: Vec3) -> [u8; 3] {
    let sum = vec3(base[0] as f32, base[1] as f32, base[2] as f32) + light;
    let sum = sum * (255. / sum.max_element().max(255.));
    [sum.x, sum.y, sum.z].map(|c| c.round() as u8)
}
#[derive(Debug)]
pub struct LightPatch {
    /// The lightmap page, x and y of the surface's piece, without the groups' light.
    pub at: (usize, usize, usize),
    pub size: (usize, usize),
    /// Group, and page, x and y of its light in `LightGroups::pages`.
    pub lights: Vec<(usize, usize, usize, usize)>,
}
impl LightGroups {
    fn parse(lumps: &[&[u8]], first_page: usize, base_pages: usize) -> Result<Self> {
        let [pages, patches, lights, names] = [4, 24, 25, 27].map(|i| lumps[i]);
        ensure!(pages.len() % (128 * 128 * 3) == 0, "Invalid group lightmap lump");
        let page_count = pages.len() / (128 * 128 * 3);
        let names = records(names, 64)?
            .map(|n| String::from_utf8_lossy(n.split(|&c| c == 0).next().unwrap_or_default()).into_owned())
            .collect::<Vec<_>>();
        let fits = |x: usize, y: usize, w: usize, h: usize| x + w <= 128 && y + h <= 128;
        let lights = records(lights, 20)?
            // Without a page the group adds nothing here (the last field then repeats the
            // surface's own flat colour, minimum light and all).
            .map(|s| Ok(if i32_at(s, 0)? < 0 { None } else { Some((count(s, 12)?, count(s, 0)?, count(s, 4)?, count(s, 8)?)) }))
            .collect::<Result<Vec<_>>>()?;
        let mut out = Vec::new();
        for s in records(patches, 44)? {
            // A surface with no lightmap has the groups' light by vertex alone.
            if i32_at(s, 0)? < 0 {
                continue;
            }
            let (page, x, y, w, h) = (count(s, 0)?, count(s, 4)?, count(s, 8)?, count(s, 12)?, count(s, 16)?);
            ensure!(page < base_pages && fits(x, y, w, h), "Light patch outside its page");
            let own = &lights[bounded(count(s, 24)?, count(s, 28)?, lights.len())?];
            let own = own.iter().flatten().copied().collect::<Vec<_>>();
            ensure!(own.iter().all(|&(g, p, x, y)| g < names.len() && p < page_count && fits(x, y, w, h)), "Group light outside its page");
            out.push(LightPatch { at: (first_page + page, x, y), size: (w, h), lights: own });
        }
        Ok(Self { names, pages: pages.to_vec(), patches: out, vertices: Vec::new() })
    }
    /// The groups' light on the surfaces lit by vertex, given each surface's record in lump 24 (or -1).
    fn read_vertices(&mut self, lumps: &[&[u8]], surfaces: &[Surface], patch_of: impl Fn(usize) -> Result<i32>) -> Result<()> {
        if self.names.is_empty() {
            return Ok(());
        }
        let [base, group, patches, lights] = [22, 23, 24, 26].map(|i| lumps[i]);
        let colors = |lump: &[u8], first: usize, n: usize| -> Result<Vec<[u8; 3]>> {
            Ok(lump[bounded(first.saturating_mul(3), n * 3, lump.len())?].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
        };
        for (surface, s) in surfaces.iter().enumerate().filter(|(_, s)| s.lightmap < 0) {
            let Ok(patch) = usize::try_from(patch_of(surface)?) else { continue };
            let patch = &patches[bounded(patch.saturating_mul(44), 44, patches.len())?];
            // Some that are never drawn have no colours.
            let Ok(first) = count(patch, 32) else { continue };
            let mut own = Vec::new();
            for k in bounded(count(patch, 36)?, count(patch, 40)?, lights.len() / 12)? {
                let light = &lights[k * 12..][..12];
                // As with lightmaps, without colours the group adds nothing here.
                if let Ok(first) = count(light, 4) {
                    let g = count(light, 0)?;
                    ensure!(g < self.names.len(), "Vertex light of an unknown group");
                    own.push((g, colors(group, first, s.vertex_count)?));
                }
            }
            if !own.is_empty() {
                self.vertices.push(LightVertices { surface, base: colors(base, first, s.vertex_count)?, lights: own });
            }
        }
        Ok(())
    }
}
/// The skill a map is loaded for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
    Nightmare,
}
impl Difficulty {
    /// The difficulty a skill setting stands for: 0 is the easiest.
    pub fn for_skill(skill: f32) -> Self {
        match skill.round() as i32 { i32::MIN..=0 => Difficulty::Easy, 1 => Difficulty::Normal, _ => Difficulty::Hard }
    }

    /// Its number as a skill, what [`Difficulty::for_skill`] takes back.
    pub fn skill(self) -> f32 { self as u8 as f32 }

    /// Whether an entity with these spawn flags is in the map at this skill: the original inhibit
    /// bits, of which Hard and Nightmare share the hard set.
    pub fn allows(self, flags: u32) -> bool {
        flags & (1 << [8, 9, 10, 10][self as usize]) == 0
    }
}
#[derive(Debug)]
pub struct Bsp {
    pub visibility: crate::visibility::Visibility,
    pub difficulty: Difficulty,
    pub models: Vec<Model>,
    pub fogs: Vec<Fog>,
    pub shaders: Vec<Shader>,
    pub vertices: Vec<MapVertex>,
    pub indices: Vec<usize>,
    pub surfaces: Vec<Surface>,
    pub lightmaps: Vec<u8>,
    pub light_groups: LightGroups,
    pub light_grid: Option<crate::light_grid::LightGrid>,
    pub entities: Vec<BTreeMap<String, String>>,
    pub world_surfaces: std::ops::Range<usize>,
    pub planes: Vec<Plane>,
    pub side_planes: Vec<usize>,
    pub brushes: Vec<MapBrush>,
    pub world_brushes: std::ops::Range<usize>,
    pub world_min: Vec3,
    pub world_max: Vec3,
}

fn i32_at(b: &[u8], o: usize) -> Result<i32> {
    let end = o.checked_add(4).context("Offset overflow")?;
    Ok(i32::from_le_bytes(
        b.get(o..end).context("Truncated BSP field")?.try_into()?,
    ))
}
fn count(b: &[u8], o: usize) -> Result<usize> {
    usize::try_from(i32_at(b, o)?).context("Negative BSP count or offset")
}
fn f32_at(b: &[u8], o: usize) -> Result<f32> {
    let f = f32::from_bits(i32_at(b, o)? as u32);
    ensure!(f.is_finite(), "Non-finite BSP coordinate");
    Ok(f)
}
fn vec_at(b: &[u8], o: usize) -> Result<Vec3> {
    Ok(vec3(f32_at(b, o)?, f32_at(b, o + 4)?, f32_at(b, o + 8)?))
}
fn records(b: &[u8], stride: usize) -> Result<std::slice::ChunksExact<'_, u8>> {
    ensure!(
        b.len() % stride == 0,
        "Lump length {} is not a multiple of {stride}",
        b.len()
    );
    Ok(b.chunks_exact(stride))
}
fn bounded(first: usize, size: usize, total: usize) -> Result<std::ops::Range<usize>> {
    let end = first.checked_add(size).context("BSP range overflow")?;
    ensure!(end <= total, "BSP range {first}..{end} exceeds {total}");
    Ok(first..end)
}

/// Where one vertex keeps its fields; position and texture coordinates never move.
#[derive(Clone, Copy)]
struct VertexLayout {
    size: usize,
    normal: usize,
    light_uv: usize,
    color: usize,
}
/// One map format of the Quake 3 family. Adding a game with another variant means adding
/// one entry here. The rest of the engine sees the same `Bsp`.
#[derive(Clone, Copy)]
struct Layout {
    /// Byte offset of the lump table, and how many lumps it holds.
    table: usize,
    count: usize,
    shaders: usize,
    shader_size: usize,
    planes: usize,
    lightmaps: usize,
    /// A second lightmap bank, chosen by bit 30 of a surface's lightmap index.
    second_lightmaps: Option<usize>,
    surfaces: usize,
    surface_size: usize,
    vertices: usize,
    vertex: VertexLayout,
    indices: usize,
    leaf_faces: usize,
    leaves: usize,
    nodes: usize,
    sides: usize,
    side_material_first: bool,
    brushes: usize,
    brush_count_first: bool,
    /// Whether a leaf gives the number of its surfaces before the first of them.
    leaf_count_first: bool,
    fogs: Option<usize>,
    models: usize,
    entities: usize,
    visibility: usize,
    /// The light for things that aren't part of the map, for the games that use it so far.
    light_grid: Option<usize>,
}
const Q3_VERTEX: VertexLayout = VertexLayout { size: 44, normal: 28, light_uv: 20, color: 40 };
/// Alice (Ritual, 2000).
const FAKK_42: Layout = Layout {
    table: 12, count: 20, shaders: 0, shader_size: 76, planes: 1, lightmaps: 2, second_lightmaps: None, surfaces: 3,
    surface_size: 108, vertices: 4, vertex: Q3_VERTEX, indices: 5, leaf_faces: 7, leaves: 8,
    nodes: 9, sides: 10, side_material_first: false, brushes: 11, brush_count_first: false, leaf_count_first: false,
    fogs: Some(12), models: 13, entities: 14, visibility: 15, light_grid: None,
};
/// Elite Force II (Ritual, 2003). Worked out from the map files themselves.
const EF2_20: Layout = Layout {
    table: 12, count: 30, shaders: 0, shader_size: 76, planes: 1, lightmaps: 2, second_lightmaps: Some(3), surfaces: 5,
    surface_size: 132, vertices: 6,
    vertex: VertexLayout { size: 48, normal: 20, light_uv: 40, color: 32 },
    indices: 7, leaf_faces: 9, leaves: 10, nodes: 11, sides: 12, side_material_first: true,
    brushes: 13, brush_count_first: true, leaf_count_first: true, fogs: Some(14), models: 15, entities: 16, visibility: 17, light_grid: None,
};
/// Stock Quake III Arena and close relatives.
const IBSP_46: Layout = Layout {
    table: 8, count: 17, shaders: 1, shader_size: 72, planes: 2, lightmaps: 14, second_lightmaps: None, surfaces: 13,
    surface_size: 104, vertices: 10, vertex: Q3_VERTEX, indices: 11, leaf_faces: 5, leaves: 4,
    nodes: 3, sides: 9, side_material_first: false, brushes: 8, brush_count_first: false, leaf_count_first: false,
    fogs: Some(12), models: 7, entities: 0, visibility: 16, light_grid: Some(15),
};
impl Layout {
    fn detect(b: &[u8]) -> Result<Self> {
        ensure!(b.len() >= 8, "Truncated BSP header");
        Ok(match (&b[..4], i32_at(b, 4)?) {
            (b"FAKK", 42) => FAKK_42,
            (b"EF2!", 20) => EF2_20,
            (b"IBSP", 46) => IBSP_46,
            (magic, version) => bail!(
                "Unsupported BSP format {} version {version}",
                String::from_utf8_lossy(magic)
            ),
        })
    }
}

/// A tile of a terrain surface (Elite Force II): a square grid of vertices, row by row, and the
/// triangles between them that are there. Their diagonals alternate, and where the map cut a hole
/// (a cave's mouth, a corridor running under a hill) they are left out.
pub const TERRAIN: i32 = 5;

impl Bsp {
    /// A model with an origin brush is stored about its entity's `origin`. `IBSP` and `EF2!` maps'
    /// are brought into world space here, so that nothing else has to know; a `FAKK` map's stay as
    /// stored, for its game places them itself (`render::Drawing::brushes_about_origin`).
    pub(crate) fn place_by_format(&mut self, magic: &[u8]) {
        if matches!(magic, b"IBSP" | b"EF2!") {
            self.place_inline_models();
        }
    }
    fn place_inline_models(&mut self) {
        for index in 0..self.entities.len() {
            let e = &self.entities[index];
            let Some(model) = e
                .get("model")
                .and_then(|m| m.strip_prefix('*'))
                .and_then(|m| m.parse::<usize>().ok())
                .filter(|m| *m > 0 && *m < self.models.len())
            else {
                continue;
            };
            let Some(origin) = e.get("origin").and_then(|o| crate::bsp::vector(o)) else { continue };
            self.shift_model(model, origin);
        }
    }
    fn shift_model(&mut self, model: usize, by: Vec3) {
        let m = &mut self.models[model];
        m.min += by;
        m.max += by;
        let (surfaces, brushes) = (m.surfaces.clone(), m.brushes.clone());
        for surface in &self.surfaces[surfaces] {
            for v in &mut self.vertices[surface.first_vertex..surface.first_vertex + surface.vertex_count] {
                v.position += by;
            }
        }
        // Planes may be shared with other brushes, so each side gets its own moved copy.
        for brush in &self.brushes[brushes] {
            for side in brush.sides.clone() {
                let plane = &self.planes[self.side_planes[side]];
                let moved = Plane { normal: plane.normal, distance: plane.distance + plane.normal.dot(by) };
                self.side_planes[side] = self.planes.len();
                self.planes.push(moved);
            }
        }
    }
    pub fn parse(b: &[u8]) -> Result<Self> {
        let mut map = Self::parse_lumps(b)?;
        if let Some(magic) = b.get(..4) {
            map.place_by_format(magic);
        }
        Ok(map)
    }
    fn parse_lumps(b: &[u8]) -> Result<Self> {
        let layout = Layout::detect(b)?;
        let mut lumps = Vec::new();
        let mut ranges = Vec::new();
        let header = layout.table + layout.count * 8;
        ensure!(b.len() >= header, "Truncated BSP header");
        for i in 0..layout.count {
            let offset = count(b, layout.table + i * 8)?;
            let length = count(b, layout.table + 4 + i * 8)?;
            let range = bounded(offset, length, b.len())?;
            if length > 0 {
                ensure!(offset >= header, "Lump overlaps header");
                ranges.push(range.clone());
            }
            lumps.push(&b[range]);
        }
        ranges.sort_by_key(|r| r.start);
        ensure!(
            ranges.windows(2).all(|w| w[0].end <= w[1].start),
            "Overlapping BSP lumps"
        );
        let shaders = records(lumps[layout.shaders], layout.shader_size)?
            .map(|s| {
                let n = s[..64].iter().position(|&b| b == 0).unwrap_or(64);
                Ok(Shader {
                    name: std::str::from_utf8(&s[..n])?.to_owned(),
                    flags: i32_at(s, 64)?,
                    contents: i32_at(s, 68)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let vertices = records(lumps[layout.vertices], layout.vertex.size)?
            .map(|s| {
                let v = layout.vertex;
                Ok(MapVertex {
                    position: vec_at(s, 0)?,
                    normal: vec_at(s, v.normal)?.normalize_or_zero(),
                    uv: vec2(f32_at(s, 12)?, f32_at(s, 16)?),
                    // A few shipped Elite Force II vertices hold NaN here, on surfaces without a lightmap.
                    light_uv: vec2(
                        f32::from_bits(i32_at(s, v.light_uv)? as u32),
                        f32::from_bits(i32_at(s, v.light_uv + 4)? as u32),
                    )
                    .is_finite()
                    .then(|| vec2(f32_at(s, v.light_uv).unwrap_or(0.), f32_at(s, v.light_uv + 4).unwrap_or(0.)))
                    .unwrap_or(Vec2::ZERO),
                    color: s[v.color..v.color + 4].try_into()?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let indices = records(lumps[layout.indices], 4)?
            .map(|s| count(s, 0))
            .collect::<Result<Vec<_>>>()?;
        ensure!(
            lumps[layout.lightmaps].len() % (128 * 128 * 3) == 0,
            "Invalid lightmap lump"
        );
        let mut lightmaps = lumps[layout.lightmaps].to_vec();
        let first_bank = lightmaps.len() / (128 * 128 * 3);
        if let Some(second) = layout.second_lightmaps {
            ensure!(lumps[second].len() % (128 * 128 * 3) == 0, "Invalid lightmap lump");
            lightmaps.extend_from_slice(lumps[second]);
        }
        let mut light_groups = match layout.second_lightmaps {
            Some(second) => LightGroups::parse(&lumps, first_bank, lumps[second].len() / (128 * 128 * 3))?,
            None => LightGroups::default(),
        };
        let lightmap_count = lightmaps.len() / (128 * 128 * 3);
        let surfaces = records(lumps[layout.surfaces], layout.surface_size)?
            .map(|s| {
                let surface = Surface {
                    shader: count(s, 0)?,
                    kind: i32_at(s, 8)?,
                    first_vertex: count(s, 12)?,
                    vertex_count: count(s, 16)?,
                    first_index: count(s, 20)?,
                    index_count: count(s, 24)?,
                    lightmap: match i32_at(s, 28)? {
                        l if l >= 0 && l & (1 << 30) != 0 => (l & !(1 << 30)) + first_bank as i32,
                        l => l,
                    },
                    patch_width: count(s, 96)?,
                    patch_height: count(s, 100)?,
                };
                ensure!(surface.shader < shaders.len(), "Invalid shader index");
                ensure!(
                    surface.vertex_count < 60000 && surface.index_count < 180000,
                    "Surface exceeds viewer mesh capacity"
                );
                bounded(surface.first_vertex, surface.vertex_count, vertices.len())?;
                let ir = bounded(surface.first_index, surface.index_count, indices.len())?;
                ensure!(
                    indices[ir].iter().all(|&i| i < surface.vertex_count),
                    "Invalid surface-relative vertex index"
                );
                ensure!(
                    surface.lightmap < 0 || (surface.lightmap as usize) < lightmap_count,
                    "Invalid lightmap index"
                );
                if surface.kind == 2 {
                    ensure!(
                        surface.patch_width >= 3
                            && surface.patch_height >= 3
                            && surface.patch_width <= 65
                            && surface.patch_height <= 65
                            && surface.patch_width % 2 == 1
                            && surface.patch_height % 2 == 1,
                        "Invalid quadratic patch dimensions"
                    );
                    ensure!(
                        surface.patch_width * surface.patch_height == surface.vertex_count,
                        "Patch control point count mismatch"
                    );
                } else if surface.kind == 1 || surface.kind == 3 {
                    ensure!(surface.index_count % 3 == 0, "Incomplete surface triangle");
                }
                Ok(surface)
            })
            .collect::<Result<Vec<_>>>()?;
        light_groups.read_vertices(&lumps, &surfaces, |i| i32_at(lumps[layout.surfaces], i * layout.surface_size + 108))?;
        let planes = records(lumps[layout.planes], 16)?
            .map(|s| {
                let normal = vec_at(s, 0)?;
                let distance = f32_at(s, 12)?;
                let length = normal.length();
                ensure!((length - 1.).abs() < 0.02, "Invalid collision plane normal");
                Ok(Plane {
                    normal: normal / length,
                    distance: distance / length,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let side_planes = records(lumps[layout.sides], 8)?
            .map(|s| {
                let (plane, material) = if layout.side_material_first { (4, 0) } else { (0, 4) };
                let plane = count(s, plane)?;
                ensure!(plane < planes.len(), "Invalid brush side plane");
                ensure!(count(s, material)? < shaders.len(), "Invalid brush side material");
                Ok(plane)
            })
            .collect::<Result<Vec<_>>>()?;
        let brushes = records(lumps[layout.brushes], 12)?
            .map(|s| {
                let shader = count(s, 8)?;
                ensure!(shader < shaders.len(), "Invalid brush material");
                let (first, sides) = if layout.brush_count_first { (4, 0) } else { (0, 4) };
                let sides = bounded(count(s, first)?, count(s, sides)?, side_planes.len())?;
                ensure!(
                    sides.len() >= 4 && sides.len() <= 256,
                    "Invalid convex brush side count"
                );
                Ok(MapBrush { sides, shader })
            })
            .collect::<Result<Vec<_>>>()?;
        let models = records(lumps[layout.models], 40)?
            .map(|m| {
                let min = vec_at(m, 0)?;
                let max = vec_at(m, 12)?;
                ensure!(min.cmple(max).all(), "Inverted model bounds");
                Ok(Model {
                    min,
                    max,
                    surfaces: bounded(count(m, 24)?, count(m, 28)?, surfaces.len())?,
                    brushes: bounded(count(m, 32)?, count(m, 36)?, brushes.len())?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let world = models.first().context("Missing world model")?;
        let world_surfaces = world.surfaces.clone();
        let world_brushes = world.brushes.clone();
        let world_min = world.min;
        let world_max = world.max;
        let fogs = records(layout.fogs.map_or(&[][..], |i| lumps[i]), 72)?
            .map(|f| {
                let end = f[..64].iter().position(|&v| v == 0).unwrap_or(64);
                let brush = count(f, 64)?;
                ensure!(brush < brushes.len(), "Invalid fog brush");
                let side = i32_at(f, 68)?;
                ensure!(
                    side == -1 || (side >= 0 && (side as usize) < brushes[brush].sides.len()),
                    "Invalid fog side"
                );
                Ok(Fog {
                    shader: std::str::from_utf8(&f[..end])?.to_ascii_lowercase(),
                    brush,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let entity_text = String::from_utf8_lossy(lumps[layout.entities]);
        let entity_text = entity_text.trim_end_matches('\0');
        let entities = parse_entities(entity_text)?;
        let visibility = crate::visibility::Visibility::parse(
            lumps[layout.nodes],
            lumps[layout.leaves],
            lumps[layout.leaf_faces],
            lumps[layout.visibility],
            planes.len(),
            surfaces.len(),
            layout.leaf_count_first,
        )?;
        Ok(Self {
            visibility,
            difficulty: Default::default(),
            models,
            fogs,
            shaders,
            vertices,
            indices,
            surfaces,
            lightmaps,
            light_groups,
            light_grid: layout.light_grid.and_then(|l| crate::light_grid::LightGrid::parse(lumps[l], world_min, world_max)),
            entities,
            world_surfaces,
            planes,
            side_planes,
            brushes,
            world_brushes,
            world_min,
            world_max,
        })
    }

    pub fn spawn(&self) -> (Vec3, f32) {
        let entity = self
            .entities
            .iter()
            .filter(|e| e.get("classname").is_some_and(|c| c == "info_player_start"))
            .min_by_key(|e| e.get("targetname").map(String::as_str).unwrap_or(""));
        if let Some(e) = entity {
            if let Some(origin) = e.get("origin") {
                let c = origin
                    .split_whitespace()
                    .filter_map(|s| s.parse::<f32>().ok())
                    .collect::<Vec<_>>();
                if c.len() == 3 && c.iter().all(|v| v.is_finite()) {
                    let yaw = e
                        .get("angle")
                        .and_then(|s| s.parse::<f32>().ok())
                        .filter(|v| v.is_finite())
                        .unwrap_or(0.)
                        .to_radians();
                    return (vec3(c[0], c[1], c[2] + 48.), yaw);
                }
            }
        }
        (
            self.vertices
                .first()
                .map(|v| v.position + vec3(0., 0., 64.))
                .unwrap_or(Vec3::ZERO),
            0.,
        )
    }

    /// Convert quadratic control grids to explicit triangles; ordinary faces use relative indices.
    pub fn triangulate(&self, surface: &Surface) -> (Vec<MapVertex>, Vec<u16>) {
        let verts =
            &self.vertices[surface.first_vertex..surface.first_vertex + surface.vertex_count];
        if surface.kind != 2 {
            return (
                verts.to_vec(),
                self.indices[surface.first_index..surface.first_index + surface.index_count]
                    .iter()
                    .map(|&i| i as u16)
                    .collect(),
            );
        }
        const STEPS: usize = 4;
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for py in (0..surface.patch_height - 2).step_by(2) {
            for px in (0..surface.patch_width - 2).step_by(2) {
                let base = vertices.len() as u16;
                for y in 0..=STEPS {
                    for x in 0..=STEPS {
                        let bu = bernstein(x as f32 / STEPS as f32);
                        let bv = bernstein(y as f32 / STEPS as f32);
                        let mut v = MapVertex {
                            position: Vec3::ZERO,
                            normal: Vec3::ZERO,
                            uv: Vec2::ZERO,
                            light_uv: Vec2::ZERO,
                            color: [255; 4],
                        };
                        let mut color = [0.; 4];
                        for j in 0..3 {
                            for i in 0..3 {
                                let c = &verts[(py + j) * surface.patch_width + px + i];
                                let w = bu[i] * bv[j];
                                v.position += c.position * w;
                                v.normal += c.normal * w;
                                v.uv += c.uv * w;
                                v.light_uv += c.light_uv * w;
                                for (k, value) in color.iter_mut().enumerate() {
                                    *value += c.color[k] as f32 * w;
                                }
                            }
                        }
                        v.color = color.map(|c| c.clamp(0., 255.) as u8);
                        v.normal = v.normal.normalize_or_zero();
                        vertices.push(v);
                    }
                }
                for y in 0..STEPS {
                    for x in 0..STEPS {
                        let a = base + (y * (STEPS + 1) + x) as u16;
                        let c = a + (STEPS + 1) as u16;
                        indices.extend_from_slice(&[a, c, a + 1, a + 1, c, c + 1]);
                    }
                }
            }
        }
        (vertices, indices)
    }
}

fn bernstein(t: f32) -> [f32; 3] {
    [(1. - t) * (1. - t), 2. * t * (1. - t), t * t]
}

/// Small lexer shared by entity and material files. Handles comments and quoted values.
pub fn tokens(s: &str) -> Result<Vec<String>> {
    let mut chars = s.chars().peekable();
    let mut out = Vec::new();
    while let Some(c) = chars.next() {
        if c.is_whitespace() || c == '\0' {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            for c in chars.by_ref() {
                if c == '\n' {
                    break;
                }
            }
            continue;
        }
        if c == '{' || c == '}' {
            out.push(c.to_string());
            continue;
        }
        if c == '"' {
            let mut token = String::new();
            let mut closed = false;
            while let Some(c) = chars.next() {
                if c == '"' {
                    closed = true;
                    break;
                }
                if c == '\\' && chars.peek() == Some(&'"') {
                    chars.next();
                    token.push('"');
                } else {
                    token.push(c);
                }
            }
            ensure!(closed, "Unterminated quoted string");
            out.push(token);
        } else {
            let mut token = c.to_string();
            while chars
                .peek()
                .is_some_and(|c| !c.is_whitespace() && *c != '{' && *c != '}')
            {
                token.push(chars.next().unwrap());
            }
            out.push(token);
        }
    }
    Ok(out)
}

/// The entities of an `IBSP` 46 map alone, for a check that reads many maps.
pub fn entities_of(data: &[u8]) -> Result<Vec<BTreeMap<String, String>>> {
    let word = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let (start, len) = (word(8).context("Map cut short")?, word(12).context("Map cut short")?);
    let text = data.get(start..start.saturating_add(len)).context("Entities outside the map")?;
    parse_entities(String::from_utf8_lossy(text).trim_end_matches('\0'))
}

fn parse_entities(s: &str) -> Result<Vec<BTreeMap<String, String>>> {
    let t = tokens(s)?;
    let mut i = 0;
    let mut out = Vec::new();
    while i < t.len() {
        ensure!(t[i] == "{", "Expected entity opening brace");
        i += 1;
        let mut entity = BTreeMap::new();
        loop {
            let key = t.get(i).context("Unclosed entity")?;
            if key == "}" {
                i += 1;
                break;
            }
            if key == "{" {
                bail!("Unexpected nested entity");
            }
            let value = t.get(i + 1).context("Missing entity value")?;
            ensure!(value != "}" && value != "{", "Missing entity value");
            entity.insert(key.to_owned(), value.to_owned());
            i += 2;
        }
        out.push(entity);
    }
    Ok(out)
}

#[cfg(test)]
mod placing_tests {
    use super::*;

    impl Bsp {
            /// A floor and, as its one inline model, a thin upright slab; no entities.
            pub(crate) fn two_boxes() -> Self {
            let boxes = [
                (vec3(-500., -500., -20.), vec3(500., 500., 0.)),
                (vec3(0., -3., 0.), vec3(64., 3., 96.)),
            ];
            let mut planes = Vec::new();
            for (min, max) in boxes {
                for axis in 0..3 {
                    let mut n = Vec3::ZERO;
                    n[axis] = 1.;
                    planes.push(Plane {
                        normal: n,
                        distance: max[axis],
                    });
                    planes.push(Plane {
                        normal: -n,
                        distance: -min[axis],
                    });
                }
            }
            Self {
                visibility: Default::default(),
                difficulty: Default::default(),
                models: boxes
                    .into_iter()
                    .enumerate()
                    .map(|(i, (min, max))| Model {
                        min,
                        max,
                        surfaces: 0..0,
                        brushes: i..i + 1,
                    })
                    .collect(),
                fogs: Vec::new(),
                shaders: vec![Shader {
                    name: String::new(),
                    flags: 0,
                    contents: 1,
                }],
                vertices: Vec::new(),
                indices: Vec::new(),
                surfaces: Vec::new(),
                lightmaps: Vec::new(),
                light_groups: Default::default(),
                light_grid: None,
                entities: vec![],
                world_surfaces: 0..0,
                planes,
                side_planes: (0..12).collect(),
                brushes: vec![
                    MapBrush {
                        sides: 0..6,
                        shader: 0,
                    },
                    MapBrush {
                        sides: 6..12,
                        shader: 0,
                    },
                ],
                world_brushes: 0..1,
                world_min: boxes[0].0,
                world_max: boxes[0].1,
            }
        }
        pub(crate) fn parse_for_test() -> Self {
            let vertex = |p: Vec3| MapVertex { position: p, normal: Vec3::Z, uv: Vec2::ZERO, light_uv: Vec2::ZERO, color: [255; 4] };
            let surface = |first: usize| Surface {
                shader: 0, kind: 1, first_vertex: first, vertex_count: 1, first_index: 0, index_count: 0,
                lightmap: -1, patch_width: 0, patch_height: 0,
            };
            Self {
                visibility: Default::default(),
                difficulty: Default::default(),
                models: vec![
                    Model { min: Vec3::ZERO, max: Vec3::ZERO, surfaces: 1..2, brushes: 0..0 },
                    Model { min: Vec3::splat(-10.), max: Vec3::splat(10.), surfaces: 0..1, brushes: 0..1 },
                ],
                fogs: vec![],
                shaders: vec![],
                vertices: vec![vertex(vec3(1., 2., 3.)), vertex(Vec3::splat(5.))],
                indices: vec![],
                surfaces: vec![surface(0), surface(1)],
                lightmaps: vec![],
                light_groups: Default::default(),
                light_grid: None,
                entities: vec![],
                world_surfaces: 1..2,
                planes: vec![Plane { normal: Vec3::X, distance: 10. }],
                side_planes: vec![0],
                brushes: vec![MapBrush { sides: 0..1, shader: 0 }],
                world_brushes: 0..0,
                world_min: Vec3::ZERO,
                world_max: Vec3::ZERO,
            }
        }
    }

    #[test]
    fn a_moving_models_curved_bars_are_solid() {
        let mut map = Bsp::parse_for_test();
        let corner = |x: f32, z: f32| MapVertex {
            position: vec3(x, 0., z), normal: Vec3::Y, uv: Vec2::ZERO, light_uv: Vec2::ZERO, color: [255; 4],
        };
        map.vertices = (0..9).map(|i| corner((i % 3) as f32 * 40. - 40., (i / 3) as f32 * 40. - 40.)).collect();
        map.shaders = vec![Shader { name: String::new(), flags: 0, contents: 1 }];
        map.models[1].brushes = 0..0;
        let bars = &mut map.surfaces[0];
        (bars.kind, bars.vertex_count, bars.patch_width, bars.patch_height) = (2, 9, 3, 3);
        let blocked = |map: &Bsp| {
            let shape = crate::collision::Collider::model_and_patches(map, 1).unwrap();
            shape.touches(vec3(0., -50., 0.), vec3(0., 50., 0.), Vec3::splat(8.))
        };
        assert!(blocked(&map));
        map.shaders[0].contents = 0;
        assert!(!blocked(&map), "a patch of something not solid stays open");
    }
    /// TC-5 (R-EF-002.C2): a model with an origin brush is stored about its entity's `origin`, and
    /// is put there for the formats whose games don't place it themselves.
    #[test]
    fn a_model_stored_about_its_origin_is_put_where_it_stands() {
        for (magic, moved) in [(b"IBSP", 100.), (b"EF2!", 100.), (b"FAKK", 0.)] {
            let mut map = Bsp::parse_for_test();
            map.entities = vec![[("model", "*1"), ("origin", "100 0 0")].map(|(k, v)| (k.to_owned(), v.to_owned())).into()];
            map.place_by_format(magic);
            assert_eq!(map.models[1].min, vec3(moved - 10., -10., -10.), "{}", String::from_utf8_lossy(magic));
        }
    }
    #[test]
    fn an_inline_model_moves_to_its_origin_with_its_own_planes() {
        let mut map = Bsp::parse_for_test();
        map.shift_model(1, vec3(100., 0., 0.));
        assert_eq!((map.models[1].min, map.models[1].max), (vec3(90., -10., -10.), vec3(110., 10., 10.)));
        assert_eq!(map.vertices[0].position, vec3(101., 2., 3.));
        assert_eq!(map.vertices[1].position, vec3(5., 5., 5.), "another model's vertex stays");
        let moved = &map.planes[map.side_planes[0]];
        assert_eq!((moved.normal, moved.distance), (Vec3::X, 110.));
        assert_eq!(map.planes[0].distance, 10., "the shared plane is left for others");
    }
}

/// Three numbers in an entity's value, such as its `origin`.
pub fn vector(s: &str) -> Option<Vec3> {
    let v = s
        .split_whitespace()
        .map(str::parse::<f32>)
        .collect::<std::result::Result<Vec<_>, _>>()
        .ok()?;
    if v.len() != 3 || v.iter().any(|v| !v.is_finite()) {
        None
    } else {
        Some(vec3(v[0], v[1], v[2]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty_map() -> Vec<u8> {
        let mut b = vec![0u8; 212];
        b[..4].copy_from_slice(b"FAKK");
        b[4..8].copy_from_slice(&42i32.to_le_bytes());
        b[12 + 13 * 8..16 + 13 * 8].copy_from_slice(&172i32.to_le_bytes());
        b[16 + 13 * 8..20 + 13 * 8].copy_from_slice(&40i32.to_le_bytes());
        b
    }
    #[test]
    fn valid_empty_map() {
        assert!(Bsp::parse(&empty_map()).is_ok());
    }
    #[test]
    fn validates_inline_models_and_fog_brush_references() {
        let mut b = empty_map();
        b.extend_from_slice(&[0; 40]);
        b[16 + 13 * 8..20 + 13 * 8].copy_from_slice(&80i32.to_le_bytes());
        assert!(Bsp::parse(&b).is_ok());
        b[212 + 28..212 + 32].copy_from_slice(&1i32.to_le_bytes());
        assert!(Bsp::parse(&b).is_err());
        let mut b = empty_map();
        b[12 + 12 * 8..16 + 12 * 8].copy_from_slice(&212i32.to_le_bytes());
        b[16 + 12 * 8..20 + 12 * 8].copy_from_slice(&72i32.to_le_bytes());
        b.extend_from_slice(&[0; 72]);
        assert!(Bsp::parse(&b).is_err());
    }
    #[test]
    fn light_that_is_too_bright_keeps_its_hue() {
        // A vertex of m10l2a, whose map has the sum beside its parts.
        assert_eq!(add_light([48, 63, 48], vec3(242., 0., 0.)), [255, 55, 42]);
        assert_eq!(add_light([5, 15, 25], vec3(92., 83., 46.)), [97, 98, 71]);
    }
    #[test]
    fn a_surface_lit_by_vertex_has_each_groups_colours() {
        let ints = |v: &[i32]| v.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<_>>();
        let mut lumps = vec![Vec::new(); 30];
        lumps[22] = vec![0, 0, 0, 1, 2, 3, 4, 5, 6];
        lumps[23] = vec![9, 0, 0, 0, 9, 0];
        lumps[24] = ints(&[-1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2]);
        // The second has no colours, so it adds nothing.
        lumps[26] = ints(&[0, 0, 0, 1, -1, 7]);
        let lumps = lumps.iter().map(|l| l.as_slice()).collect::<Vec<_>>();
        let surface = |lightmap| Surface { shader: 0, kind: 3, first_vertex: 0, vertex_count: 2, first_index: 0, index_count: 0, lightmap, patch_width: 0, patch_height: 0 };
        let mut groups = LightGroups { names: vec!["a".into(), "b".into()], ..Default::default() };
        groups.read_vertices(&lumps, &[surface(-1), surface(0), surface(-1)], |i| Ok([-1, 0, 0][i])).unwrap();
        assert_eq!(groups.vertices.len(), 1);
        let v = &groups.vertices[0];
        assert_eq!((v.surface, &v.base, &v.lights), (2, &vec![[1, 2, 3], [4, 5, 6]], &vec![(0, vec![[9, 0, 0], [0, 9, 0]])]));
    }
    #[test]
    fn a_terrain_tile_has_only_the_triangles_the_map_gives_it() {
        let vertex = |x: f32, y: f32| MapVertex { position: vec3(x, y, 0.), normal: Vec3::Z, uv: Vec2::ZERO, light_uv: Vec2::ZERO, color: [255; 4] };
        let mut map = Bsp::parse(&empty_map()).unwrap();
        map.vertices = (0..3).flat_map(|y| (0..3).map(move |x| vertex(x as f32, y as f32))).collect();
        // The first square whole, half the second, and a hole where the others would be.
        map.indices = vec![4, 1, 0, 3, 4, 0, 4, 2, 1];
        let tile = Surface { shader: 0, kind: TERRAIN, first_vertex: 0, vertex_count: 9, first_index: 0, index_count: 9, lightmap: -1, patch_width: 0, patch_height: 0 };
        let (vertices, indices) = map.triangulate(&tile);
        assert_eq!((vertices.len(), indices), (9, vec![4, 1, 0, 3, 4, 0, 4, 2, 1]));
        assert!(map.triangulate(&Surface { index_count: 0, ..tile }).1.is_empty(), "cut away whole");
    }
    #[test]
    fn rejects_truncated_bad_version_negative_and_out_of_bounds() {
        for n in 0..172 {
            assert!(Bsp::parse(&vec![0; n]).is_err());
        }
        let mut b = empty_map();
        b[4] = 41;
        assert!(Bsp::parse(&b).is_err());
        b[4] = 42;
        b[12..16].copy_from_slice(&(-1i32).to_le_bytes());
        assert!(Bsp::parse(&b).is_err());
        b[12..16].copy_from_slice(&10000i32.to_le_bytes());
        assert!(Bsp::parse(&b).is_err());
    }
    #[test]
    fn entity_lexer_handles_comments_quotes_and_rejects_incomplete() {
        let e =
            parse_entities("// test\n{\"origin\" \"1 2 3\" \"classname\" \"info_player_start\"}")
                .unwrap();
        assert_eq!(e[0]["origin"], "1 2 3");
        assert!(parse_entities("{ \"key\" }").is_err());
        assert!(tokens("\"unfinished").is_err());
    }
    #[test]
    fn quadratic_basis_partitions_unity() {
        for t in [0., 0.25, 0.5, 0.75, 1.] {
            assert!((bernstein(t).iter().sum::<f32>() - 1.).abs() < 1e-6);
        }
    }
}
