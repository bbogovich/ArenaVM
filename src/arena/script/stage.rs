//! The level as a game's own script machine works it (`Rules::level_scripts`): what such a machine
//! may ask of the entities, the camera and the fade, without knowing how the shared code keeps them.
use super::world::{turn, Ent, Event, Fade, Motion, World};
use crate::collision::Collider;
use macroquad::prelude::Vec3;

/// What a world keeps for those scripts.
#[derive(Default)]
pub struct Stage {
    /// The machine's own state, which only it can read.
    pub state: Option<Box<dyn std::any::Any>>,
    /// What has been set off since it last looked, in that order.
    pub fired: Vec<usize>,
    /// The player pressed Use since it last looked.
    pub pressed: bool,
    /// What the machine counts the hits on, and how hard each was (`Ent::count_hits`).
    pub struck: Vec<(usize, f32)>,
    /// The fixtures and characters harmed since then, and whether that broke or killed each.
    pub harmed: Vec<(usize, bool)>,
    /// The doors, by model, that have opened or shut since then (`approach::STARTED` and the rest).
    pub doors: Vec<(usize, u8)>,
    /// What else has come to characters that a script may be waiting for (`fighters`).
    pub told: Vec<(usize, super::fighters::Told)>,
    /// How often each of the player's weapons has hit those who adapt to them.
    pub adapted: std::collections::BTreeMap<String, u32>,
    /// The file of a film to be shown now, the game standing still for it.
    pub film: Option<String>,
    /// Whether films fade in from black, and out to it.
    pub film_fades: [bool; 2],
}

/// The key of a trigger's facing, as three numbers.
pub const FACES: &str = "$faces";

/// The key of a thing whose hits are the level scripts' to count.
pub(in crate::arena::script) const STRUCK: &str = "$struck";

impl Ent {
    pub fn target(&self) -> &str {
        &self.target
    }
    pub fn activator(&self) -> Option<usize> {
        self.activator
    }
    /// Set a key, whatever case the map has it in.
    pub fn put_key(&mut self, name: &str, value: &str) {
        self.keys.retain(|k, _| !k.eq_ignore_ascii_case(name));
        self.keys.insert(name.to_owned(), value.to_owned());
        if name == "target" {
            self.target = value.to_ascii_lowercase();
        }
    }
    pub fn drop_key(&mut self, name: &str) {
        self.keys.retain(|k, _| !k.eq_ignore_ascii_case(name));
    }
    /// It goes off only one time more.
    pub fn only_once(&mut self) {
        self.once = true;
    }
    pub fn goes_once(&self) -> bool {
        self.once
    }
    /// Whether someone stands in its volume, or at it for one worked with the use key, as of the
    /// world's last tick.
    pub fn touched(&self) -> bool {
        self.triggerable && self.inside
    }
    /// Seconds between one going off and the next, for whoever stands in it.
    pub fn repeats_every(&mut self, seconds: f32) {
        self.delay = seconds;
    }
    /// Be something shots find, their hits put in `Stage::struck`, or with nothing no longer.
    pub fn count_hits(&mut self, health: Option<f32>) {
        self.durability = health;
        match health {
            Some(_) => self.keys.insert(STRUCK.into(), "1".into()),
            None => self.keys.remove(STRUCK),
        };
    }
}

impl World {
    /// Set something off by name for a script, or for what another sets off.
    pub fn fire_named(&mut self, name: &str, activator: Option<usize>) -> usize {
        let named = self.named(name);
        for &id in &named {
            self.ents[id].activator = activator;
            self.fire(id);
        }
        named.len()
    }
    /// Set off this one for whoever does so.
    pub fn set_off_by(&mut self, id: usize, activator: usize) {
        self.ents[id].activator = Some(activator);
        self.fire(id);
    }
    /// Call this one something else from now on.
    pub fn rename(&mut self, id: usize, name: &str) {
        let old = std::mem::replace(&mut self.ents[id].name, name.to_ascii_lowercase());
        if let Some(called) = self.by_name.get_mut(&old) {
            called.retain(|&other| other != id);
        }
        self.also_called(id, name);
    }
    /// Let targets find this one by another name than its own as well.
    pub fn also_called(&mut self, id: usize, name: &str) {
        self.by_name.entry(name.to_ascii_lowercase()).or_default().push(id);
    }
    pub fn named(&self, name: &str) -> Vec<usize> {
        if name.is_empty() { Vec::new() } else { self.all_named(name) }
    }
    /// Fire it as the shared code does by itself, on behalf of whoever set it off.
    pub fn fire_plainly(&mut self, id: usize) {
        for next in self.named(self.ents[id].target()) {
            self.ents[next].activator = self.ents[id].activator;
        }
        self.fire_now(id);
    }
    /// Take an entity to a place and a turn (pitch, yaw and roll in degrees) in some seconds.
    pub fn send(&mut self, id: usize, to: Option<Vec3>, angles: Option<Vec3>, seconds: f32) {
        let now = self.time;
        let e = &mut self.ents[id];
        let (from, there) = ((e.origin, e.rotation), (to.unwrap_or(e.origin), angles.map_or(e.rotation, turn)));
        e.pending = None;
        if seconds > 0. {
            e.motion = Some(Motion::between(from, there, now, seconds));
        } else {
            e.motion = None;
            (e.origin, e.rotation) = there;
        }
        self.collision_dirty = true;
    }
    /// What an entity fills when it stands at `at`, turned as it is now.
    pub fn shape_at(&self, id: usize, at: Vec3) -> Option<Collider> {
        let e = &self.ents[id];
        Some(e.placed(e.collider.as_ref()?, at))
    }
    /// The bounds the map gives an entity's model, when that stands at `at`. They are given for
    /// where it starts.
    pub fn box_at(&self, id: usize, at: Vec3) -> Option<(Vec3, Vec3)> {
        let e = self.ents.get(id)?;
        let (low, high) = *self.model_bounds.get(e.model?)?;
        let by = at - e.start_origin;
        Some((low + by, high + by))
    }
    pub fn map_entity(&self) -> usize {
        self.world_object
    }
    /// Look through a camera from here, or no longer through one.
    pub fn look_from(&mut self, camera: Option<(Vec3, Vec3, f32)>) {
        self.active_camera = camera.map(|_| self.cam_object);
        if let Some((origin, angles, fov)) = camera {
            let e = &mut self.ents[self.cam_object];
            (e.origin, e.fov) = (origin, fov);
            e.keys.insert("angles".into(), format!("{} {} {}", angles.x, angles.y, angles.z));
        }
    }
    /// Whether it is these scripts that hold the view: their machine keeps their camera in a save.
    pub fn scripts_look(&self) -> bool {
        self.stage.state.is_some() && self.active_camera == Some(self.cam_object)
    }
    /// The screen from one darkness (0 clear, 1 solid) to another.
    pub fn fade_over(&mut self, colour: Vec3, from: f32, to: f32, seconds: f32) {
        let start = self.time;
        self.set_fade(Some(Fade { from, to, start, time: seconds, colour }));
    }
    pub fn say_sound(&mut self, path: String, origin: Vec3, spoken: bool) {
        self.events.push(if spoken { Event::Dialog(path, origin) } else { Event::Sound(path, origin) });
    }
}
