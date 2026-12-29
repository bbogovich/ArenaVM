//! Where each map places its cast: the spawns read from the map's entities.
use super::*;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Spawn {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) clock_spawn: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) resident_spawn: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) imp_spawn: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) chess_spawn: Option<usize>,
    #[serde(default)]
    pub(super) difficulty_variant: bool,
    pub(super) name: String,
    pub(super) hidden: bool,
    pub(super) model: String,
    pub(super) origin: Vec3,
    pub(super) yaw: f32,
    pub(super) scale: f32,
    pub(super) animation: Option<String>,
}
impl Spawn {
    pub(super) fn saved_identity(&self, saved: &Self, maze: bool) -> bool {
        if self == saved { return true; }
        // Sealed-room precache actors were active in older Hedge1 and Tower1 saves.
        // Accept only that one reviewed identity change; live cast identities stay exact.
        if maze && self.hidden && !saved.hidden && self.origin.y > 6000. && self.origin.z < 1200. {
            let mut old = saved.clone();
            old.hidden = true;
            return self == &old;
        }
        false
    }
}
pub(super) fn number(e: &Entity, key: &str, default: f32) -> f32 {
    e.get(key)
        .and_then(|s| s.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}
pub(super) fn model_name(s: &str) -> Option<String> {
    let s = s
        .strip_prefix("models/")
        .unwrap_or(s)
        .strip_suffix(".tik")?;
    (!s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)))
    .then(|| s.to_lowercase())
}
pub(super) fn placements(map: &Bsp, name: &str, entry: Option<&str>, preview: bool) -> Vec<Spawn> {
    if preview && name == "skool1" && entry.is_none() {
        return [
            ("c_cheshire", -1940., 1880.),
            ("c_gnomeold", -1836., 1880.),
            ("cardguard_club", -1940., 2000.),
            ("c_insanechild_muzzle", -1836., 2000.),
        ]
        .into_iter()
        .map(|(model, x, y)| Spawn {
            resident_spawn: None,
            clock_spawn: None,
            imp_spawn: None,
            chess_spawn: None,
            difficulty_variant: false,
            name: String::new(),
            hidden: false,
            model: model.into(),
            origin: vec3(x, y, -504.),
            yaw: -std::f32::consts::FRAC_PI_2,
            scale: 1.,
            animation: None,
        })
        .collect();
    }
    map.entities
        .iter()
        .enumerate()
        .filter_map(|(id, e)| {
            if name == "hedge2" && (id == 1 || (746..=752).contains(&id)) { return None; }
            let class = e.get("classname")?.to_lowercase();
            if !(class.starts_with("characters_") || class.starts_with("enemies_")) {
                return None;
            }
            // Fortress combat is owned by Encounters; the airship cast is offstage.
            if matches!(name, "fortress1" | "fortress2") && class != "characters_cheshirecat" {
                return None;
            }
            let flags = number(e, "spawnflags", 0.) as u32;
            if !map.difficulty.allows(flags) || flags & !0x700 != 0 {
                return None;
            }
            let model = model_name(&e.get("model")?.to_lowercase())?;
            let target = e.get("targetname").map(String::as_str).unwrap_or("");
            if (name == "skool1" && class.starts_with("enemies_"))
                || (name == "gvillage" && target == "guard_rabbit")
            {
                return None;
            }
            if name == "skool2"
                && (model == "c_boojum"
                    || [
                        "old_gnome_1",
                        "old_gnome_2",
                        "gnome_killer1",
                        "gnome_killer2",
                    ]
                    .contains(&target))
            {
                return None;
            }
            let mut origin = vector(e.get("origin")?)?;
            let mut scale = number(e, "scale", 1.);
            let hidden = (name == "hedge1" && origin.y > 6000. && origin.z < 1200.)
                || (name == "tower1" && id == 410)
                || matches!(name, "fortress1" | "fortress2")
                || (name == "skool1" && ["book_cat", "shelf_cat", "mallet_cat"].contains(&target))
                || (name == "skool2" && ["mallet_cat", "dice_cat"].contains(&target))
                || (name == "gvillage"
                    && ["cat_hole1", "cat_shrink1", "climb_cat", "exit_cat"].contains(&target));
            if name == "fortress1" && target == "skool_cat" {
                origin = map
                    .entities
                    .iter()
                    .find(|e| e.get("targetname").is_some_and(|s| s == "skool_cat_node"))
                    .and_then(|e| e.get("origin"))
                    .and_then(|s| vector(s))
                    .unwrap_or(origin);
            }
            if name == "skool1" {
                let returning = entry == Some("skool1_start2");
                if [
                    "cat_fluff",
                    "gnome_shelf",
                    "tiny_gnome1",
                    "insane_actor1",
                    "insane_actor2",
                    "insane_actor3",
                ]
                .contains(&target)
                {
                    return None;
                }
                if returning
                    && (target.starts_with("library_guard")
                        || [
                            "return_insane1",
                            "return_insane2",
                            "cgd_top1",
                            "talk_gnome1",
                        ]
                        .contains(&target))
                {
                    return None;
                }
                if target == "talk_gnome1" {
                    origin = map
                        .entities
                        .iter()
                        .find(|e| e.get("targetname").is_some_and(|n| n == "gnome_start"))
                        .and_then(|e| e.get("origin"))
                        .and_then(|s| vector(s))
                        .unwrap_or(origin);
                    scale = 1.;
                }
            }
            if name == "skool2"
                && [
                    "rage_cat",
                    "dice_boojum",
                    "old_gnome_2",
                    "gnome_killer1",
                    "gnome_killer2",
                ]
                .contains(&target)
            {
                return None;
            }
            if name == "gvillage" && target == "knife_cat" {
                return None;
            }
            if name == "gvillage" && target == "cat_hole1" {
                origin = map
                    .entities
                    .iter()
                    .find(|e| e.get("targetname").is_some_and(|n| n == "cat_start_pos1"))
                    .and_then(|e| e.get("origin"))
                    .and_then(|s| vector(s))
                    .unwrap_or(origin);
                scale = 1.;
            }
            if !(0.01..=10.).contains(&scale) {
                return None;
            }
            Some(Spawn {
                resident_spawn: None,
                clock_spawn: None,
                imp_spawn: None,
                chess_spawn: None,
                difficulty_variant: flags & 0x700 != 0,
                name: target.into(),
                hidden,
                model,
                origin,
                yaw: number(e, "angle", 0.).to_radians(),
                scale,
                animation: e.get("anim").cloned(),
            })
        })
        .chain(chess_spawns::placements(map, name))
        .chain(imp_spawns::placements(map, name))
        .chain(clock_spawns::placements(map, name))
        .chain(resident_spawns::placements(map, name))
        .chain(garden::extras(map, name))
        .take(256)
        .collect()
}
pub fn placed_guards(map: &Bsp, name: &str) -> Vec<Guard> {
    placements(map, name, None, false)
        .into_iter()
        .filter(|s| s.model == "cardguard_club")
        .map(|s| Guard::new(s.origin, s.yaw, s.scale))
        .collect()
}
