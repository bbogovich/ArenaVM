//! What the player carries and fires, read from the weapon definitions. Ammunition comes in named
//! pools shared between weapons, and each weapon keeps a clip.
use super::lang::Value;
use super::vm::{float, text, Reply};
use super::world::{Binding, Ent, Event, World};
use crate::arena::actors::rig::sections;
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub struct Mode {
    pub projectile_path: String,
    pub bullet: bool,
    pub ammo: String,
    pub required: i32,
    pub clip: i32,
    pub start: i32,
    pub range: f32,
    /// How far across and up a bullet may stray over its whole range (`bulletspread`).
    pub spread: Vec2,
    /// Bullets in each shot (`bulletcount`): the field assault rifle's nine.
    pub bullets: u32,
    pub damage: f32,
    /// Each shot may do up to this much more, by chance.
    pub extra: f32,
    pub regen: f32,
    pub means: String,
    pub melee: bool,
    /// How wide, high and long a swing is (`meleeParms`).
    pub swing: Vec3,
    /// The firing clip keeps playing while the trigger is held, and each shot it lets go pays.
    pub loopfire: bool,
    /// Held to charge, let go to fire: the longest charge, in seconds.
    pub max_charge: f32,
    /// The charge picks one of so many projectiles, named by number (`chargedModels`).
    pub charged_models: u32,
    /// Fires nothing of its own: it sets off the shots already out (`firetype triggerProjectile`).
    pub trigger: bool,
    pub kick: super::quake::Kick,
    /// How far its shot bursts round what it hits, 0 for one that hurts only what it hits.
    pub burst: f32,
}

impl Mode {
    /// What it fires charged so far, 0 to 1: the disruptor's `..._scaled.tik` is `..._scaled1.tik`
    /// to `..._scaled4.tik` (gamex86.dll `0x103408e4`).
    fn projectile(&self, charge: f32) -> String {
        match self.projectile_path.strip_suffix(".tik").filter(|_| self.charged_models > 0) {
            Some(stem) => format!("{stem}{}.tik", ((charge * self.charged_models as f32) as u32 + 1).min(self.charged_models)),
            None => self.projectile_path.clone(),
        }
    }
}

#[derive(Debug, Default)]
pub struct PlayerWeapon {
    pub name: String,
    /// The kind of item it is (`typeName`), which puzzles name as the item to use on them: the
    /// Voyager and STX tricorders and the Romulan datapad are all `Tricorder`.
    pub type_name: String,
    pub path: String,
    pub view: String,
    /// `MODE1`, `MODE2`, and `MODE3`, the phaser's weak beam when it is out of ammunition.
    pub modes: [Mode; 3],
    /// Fires nothing: a tool such as the tricorder, or a weapon with no firing mode.
    pub tool: bool,
    /// The view modes it can show (`hasmodes`), in order.
    pub view_modes: Vec<String>,
    /// Its fire scans what it is aimed at (`hasscanner`): the tricorder.
    pub scanner: bool,
    /// It has the full radar (`hasradar`).
    pub radar: bool,
    /// The field of view while the aim command is held (`setzoomfov`), 0 for none. Horizontal
    /// across a 4:3 screen, as the games' fields of view are.
    pub zoom_fov: f32,
    /// The widest and narrowest fields of view its zoom stages may reach (`setstartzoom`,
    /// `setendzoom`), and how long a change of zoom takes (`setzoomtime`).
    pub zoom_range: (f32, f32),
    pub zoom_time: f32,
    /// The furthest its shots may kick the view (`maxViewShakeChange`), 0 when it doesn't say.
    pub kick_limit: f32,
}

/// Parse a weapon's `modeset` lines. Numbers not given are zero, as the game's data gives what it
/// needs; a mode with no fire type does not fire.
pub fn read_weapon(assets: &mut Assets, path: &str) -> Option<PlayerWeapon> {
    if let Some(arms) = crate::games::active().rules.arms {
        return (arms.weapon)(assets, path);
    }
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let mut weapon = PlayerWeapon { path: path.to_owned(), ..PlayerWeapon::default() };
    for (command, args) in &found.server {
        match (command.as_str(), args.as_slice()) {
            ("name", [name, ..]) => weapon.name = name.to_ascii_lowercase(),
            ("typename", [name, ..]) => weapon.type_name = name.to_ascii_lowercase(),
            ("weaponviewmodel", [view, ..]) => weapon.view = view.replace('\\', "/").to_ascii_lowercase(),
            ("hasscanner", _) => weapon.scanner = true,
            ("hasradar", _) => weapon.radar = true,
            ("hasmodes", modes) => weapon.view_modes = modes.iter().map(|m| m.to_ascii_lowercase()).collect(),
            ("setzoomfov", [fov, ..]) => weapon.zoom_fov = fov.parse().unwrap_or(0.),
            ("setstartzoom", [fov, ..]) => weapon.zoom_range.0 = fov.parse().unwrap_or(0.),
            ("setendzoom", [fov, ..]) => weapon.zoom_range.1 = fov.parse().unwrap_or(0.),
            ("maxviewshakechange", [most, ..]) => weapon.kick_limit = most.parse().unwrap_or(0.),
            ("setzoomtime", [time, ..]) => weapon.zoom_time = time.parse().unwrap_or(0.),
            // `regenammo <amount> <seconds>`: the first mode's ammunition comes back by so much
            // every so often (the phaser: 3 every 0.05 s, while it isn't fired).
            ("regenammo", [amount, time, ..]) => {
                let (amount, time) = (amount.parse::<f32>().unwrap_or(0.), time.parse::<f32>().unwrap_or(0.));
                if time > 0. {
                    weapon.modes[0].regen = amount / time;
                }
            }
            ("modeset", [mode, key, rest @ ..]) => {
                let slot = match mode.to_ascii_lowercase().as_str() {
                    "mode1" => 0,
                    "mode2" => 1,
                    "mode3" => 2,
                    _ => continue,
                };
                let m = &mut weapon.modes[slot];
                let value = rest.first().map(String::as_str).unwrap_or("");
                let number = value.parse::<f32>().unwrap_or(0.);
                match key.to_ascii_lowercase().as_str() {
                    "firetype" => {
                        let kind = value.to_ascii_lowercase();
                        m.bullet = kind == "bullet";
                        m.melee = kind == "melee";
                        m.trigger = kind == "triggerprojectile";
                    }
                    "projectile" => m.projectile_path = value.replace('\\', "/").to_ascii_lowercase(),
                    "ammotype" => m.ammo = value.to_ascii_lowercase(),
                    "ammorequired" => m.required = number as i32,
                    "clipsize" => m.clip = number as i32,
                    "startammo" => m.start = number as i32,
                    "bulletrange" => m.range = number,
                    "meleeparms" => {
                        let n = |i: usize| rest.get(i).and_then(|a| a.parse().ok()).unwrap_or(0.);
                        m.swing = vec3(n(0), n(1), n(2));
                    }
                    "bulletspread" => m.spread = vec2(number, rest.get(1).and_then(|a| a.parse().ok()).unwrap_or(number)),
                    "bulletcount" => m.bullets = number as u32,
                    "bulletdamage" | "meleedamage" => m.damage = number,
                    "regenamount" => m.regen = number,
                    "meansofdeath" => m.means = value.to_ascii_lowercase(),
                    "loopfire" => m.loopfire = true,
                    "maxchargetime" => m.max_charge = number,
                    "chargedmodels" => m.charged_models = number.max(0.) as u32,
                    "viewshake" => m.kick = super::quake::Kick::plain(number),
                    "advancedviewshake" => m.kick = super::quake::Kick::read(rest),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let [first, second, _] = &weapon.modes;
    weapon.tool = !first.bullet && !first.melee && first.projectile_path.is_empty() && !second.bullet && second.projectile_path.is_empty();
    for mode in weapon.modes.iter_mut().filter(|m| !m.projectile_path.is_empty()) {
        mode.burst = read_round(assets, &mode.projectile(1.)).filter(|r| r.splash > 0.).map_or(0., |r| r.radius);
    }
    (!weapon.name.is_empty()).then_some(weapon)
}

/// A projectile's flight and blast, from its definition and the explosion it names.
#[derive(Clone, Debug, Default)]
pub struct Round {
    pub speed: f32,
    pub direct: f32,
    pub splash: f32,
    pub radius: f32,
    pub gravity: f32,
    pub means: String,
    /// The definition of what it goes off as.
    pub explosion: String,
    /// The mark it leaves on a wall, and its radius.
    pub mark: (String, f32),
    /// It warns the characters it passes near (`notifyactors`).
    pub warns: bool,
    /// What it takes to shoot it down (`health`), 0 for one that can't be, and the box to hit
    /// (`setsize`).
    pub health: f32,
    pub size: (Vec3, Vec3),
    /// The speed of one fired with no charge (`minspeed`), when the charge sets it (`chargespeed`).
    pub uncharged: Option<f32>,
    /// Speed added whichever way it is fired (`addvelocity`).
    pub lift: Vec3,
    /// It doesn't take on the speed of whoever fires it (`addownervelocity 0`).
    pub own_speed: bool,
    /// It goes off by itself after so many seconds (`life`), 5 unless its definition says.
    pub life: Option<f32>,
    pub bounces: Bounces,
    /// What is left of its speed after each bounce (`bouncefactor`), 0 for all of it.
    pub bounce: f32,
    pub bounce_sound: String,
    /// What is heard where it goes off, beside its explosion's own.
    pub hit_sound: String,
    /// The player's second fire sets it off (`triggerdetonate`).
    pub triggered: bool,
    /// How long it lies still before it counts as on the ground (`minOnGroundTime`), and what it
    /// goes off as from then on: the explosion its `onground` clip names, its blast and radius.
    pub settles: f32,
    pub on_ground: Option<(String, f32, f32)>,
    /// It turns toward whoever a character that shot it fights, every so many seconds.
    pub pursues: Option<f32>,
    /// It looks for someone ahead and turns toward them.
    pub homing: Option<super::homing::Homing>,
    /// What it is drawn as in flight, when its game says (`shot_look`).
    pub look: &'static [super::shot_look::Part],
}

/// What a projectile bounces off (`bouncetouch`, `bouncetouch all`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Bounces {
    #[default]
    Never,
    /// What can't be hurt; it goes off on the rest.
    Walls,
    Everything,
}

/// How long a projectile lasts whose definition doesn't say (gamex86.dll `0x10355a0c`).
const LIFE: f32 = 5.;

/// The blast and radius an explosion's definition gives.
fn blast_of(assets: &mut Assets, file: &str) -> (f32, f32) {
    let (mut splash, mut radius) = (0., 0.);
    if let Ok(text) = crate::arena::models::expand(assets, file) {
        for (command, args) in &sections(&text).server {
            let number = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
            match command.as_str() {
                "explosiondamage" | "radiusdamage" | "damage" => splash = number,
                "radius" => radius = number,
                _ => {}
            }
        }
    }
    (splash, radius)
}

pub fn read_round(assets: &mut Assets, path: &str) -> Option<Round> {
    let path = if path.starts_with("models/") { path.to_owned() } else { format!("models/{path}") };
    let text = crate::arena::models::expand(assets, &path).ok()?;
    let found = sections(&text);
    let mut round = Round { speed: 1000., ..Round::default() };
    let mut explosion = None;
    let (mut hurts, mut spared) = (false, false);
    let (mut charged, mut least) = (false, 0.);
    for (command, args) in &found.server {
        let number = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
        match command.as_str() {
            "health" => round.health = number,
            "takedamage" => hurts = true,
            "proj_notshootable" => spared = true,
            "setsize" => {
                let corner = |i: usize| args.get(i).and_then(|a| crate::bsp::vector(a)).unwrap_or_default();
                round.size = (corner(0), corner(1));
            }
            "speed" => round.speed = number,
            "chargespeed" => charged = true,
            "minspeed" => least = number,
            "addvelocity" => round.lift = Vec3::from_array([0, 1, 2].map(|i| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(0.))),
            "addownervelocity" => round.own_speed = number == 0.,
            "life" => round.life = Some(number),
            "bouncetouch" => round.bounces = if args.first().is_some_and(|a| a.eq_ignore_ascii_case("all")) { Bounces::Everything } else { Bounces::Walls },
            "bouncefactor" => round.bounce = number,
            "bouncesound" => round.bounce_sound = args.first().map(|s| super::world::sound_path(s)).unwrap_or_default(),
            "triggerdetonate" => round.triggered = true,
            "minongroundtime" => round.settles = number,
            "hitdamage" => round.direct = number,
            "gravity" => round.gravity = number,
            "meansofdeath" => round.means = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "explosionmodel" => explosion = args.first().cloned(),
            "impactmarkshader" => round.mark.0 = args.first().map(|s| s.to_ascii_lowercase()).unwrap_or_default(),
            "impactmarkradius" => round.mark.1 = number,
            "notifyactors" => round.warns = number != 0.,
            _ => {}
        }
    }
    if !hurts || spared {
        round.health = 0.;
    }
    round.uncharged = charged.then_some(least);
    if let Some(file) = explosion {
        round.explosion = super::fx::model_path(&file);
        (round.splash, round.radius) = blast_of(assets, &round.explosion);
    }
    let lying = crate::games::active().rules.clips.on_ground.iter().find_map(|&n| found.clips.get(n)).and_then(|c| c.events.iter().find(|e| e.command == "explosionmodel"));
    if let Some(file) = lying.and_then(|e| e.args.first()) {
        let file = super::fx::model_path(file);
        let (splash, radius) = blast_of(assets, &file);
        round.on_ground = Some((file, splash, radius));
    }
    Some(round)
}

/// A projectile in the air.
pub struct Flying {
    /// For the effects that ride on it.
    pub id: u64,
    pub at: Vec3,
    pub velocity: Vec3,
    pub round: Round,
    pub owner: usize,
    pub damage: f32,
    pub dies: f32,
    /// When it goes off by itself, if it does.
    pub goes_off: Option<f32>,
    /// Its definition draws it in flight; if not, it's drawn as a small ball.
    pub shown: bool,
    /// Whoever it was launched at has been told.
    told: bool,
    /// What it takes yet to shoot it down.
    health: f32,
    /// Since when it has lain still.
    rests: Option<f32>,
    pub seek: super::homing::Seek,
}

#[derive(Default)]
pub struct Arsenal {
    pub weapons: Vec<Rc<PlayerWeapon>>,
    pub current: Option<usize>,
    pub ammo: BTreeMap<String, i32>,
    pub clips: BTreeMap<String, i32>,
    pub armor: f32,
    /// The field of view of a zoom the game works itself (`Rules::arms`), horizontal across 4:3,
    /// or 0 for none. The view takes it at once and the look slows with it.
    pub sight: f32,
    pub no_damage: bool,
    pub immobile: bool,
    /// The hands on screen.
    pub view_ent: Option<usize>,
    view_name: String,
    pub ready_at: f32,
    /// A melee swing is under way until then.
    pub swing_until: f32,
    pub mode: usize,
    pub eye: Vec3,
    pub forward: Vec3,
    pub rotation: Quat,
    pub shots: u32,
    pub hits: u32,
    regen: f32,
    pub flash: f32,
    /// The trigger was held this frame; cleared as the hands are moved.
    pub held: bool,
    /// The mode whose firing clip is playing for as long as the trigger is held.
    pub firing: Option<usize>,
    /// The mode being charged, and since when.
    pub charging: Option<(usize, f32)>,
    /// How far the shot being fired was charged, 0 to 1.
    pub charge: f32,
    /// The hands are being put away before the next weapon comes up.
    pub lowering: bool,
    /// A held mode ran out of ammunition part way.
    dry: bool,
    /// The hands' clip last frame, for `ARENAVM_TRACE_WEAPON`.
    traced: String,
    /// Put away by the player (`+holster`) or a script (`holster`) until raised again.
    pub holstered: bool,
    /// `disableuseweapon`: no weapon can be taken out or changed. One already out still fires, as
    /// the bat'leth does in m9l1a's duel.
    pub locked: bool,
    /// The aim command is held: the view narrows to the weapon's `setzoomfov`.
    pub aiming: bool,
    /// The zoom stage the hands' `setzoomstage` events have stepped to (0 for none), and the
    /// stages' fields of view.
    zoom_stage: usize,
    zoom_stages: Vec<f32>,
}

/// Pool sizes. Weapons state what they use, not how much a pool holds; these are provisional.
pub const MAX_AMMO: i32 = 400;

impl Arsenal {
    pub fn weapon(&self) -> Option<&Rc<PlayerWeapon>> {
        self.weapons.get(self.current?)
    }
    /// Take a weapon, with its starting ammunition. Having it already only adds the ammunition.
    pub fn give(&mut self, weapon: Rc<PlayerWeapon>) -> bool {
        for mode in &weapon.modes {
            if !mode.ammo.is_empty() && mode.start > 0 {
                let pool = self.ammo.entry(mode.ammo.clone()).or_default();
                *pool = (*pool + mode.start).min(MAX_AMMO);
            }
        }
        if self.weapons.iter().any(|w| w.name == weapon.name) {
            return false;
        }
        let clip = weapon.modes[0].clip;
        if clip > 0 {
            let pool = self.ammo.entry(weapon.modes[0].ammo.clone()).or_default();
            let fill = clip.min(*pool);
            *pool -= fill;
            self.clips.insert(weapon.name.clone(), fill);
        }
        self.weapons.push(weapon);
        true
    }
    pub fn select(&mut self, name: &str) -> bool {
        let wanted = name.to_ascii_lowercase();
        match self.weapons.iter().position(|w| w.name == wanted) {
            Some(at) => {
                self.choose(at);
                true
            }
            None => false,
        }
    }
    /// The slot of the weapon that is this item, by its name or its kind (`typeName`).
    pub fn item_slot(&self, item: &str) -> Option<usize> {
        let item = item.trim().to_ascii_lowercase();
        let current = self.current.filter(|&c| self.weapons.get(c).is_some_and(|w| w.name == item || w.type_name == item));
        current.or_else(|| self.weapons.iter().position(|w| w.name == item || w.type_name == item))
    }
    pub fn cycle(&mut self, by: i32) {
        let count = self.weapons.len() as i32;
        if count > 0 {
            let from = self.current.map_or(0, |c| c as i32);
            self.choose((from + by).rem_euclid(count) as usize);
        }
    }
    /// Take out the weapon in this slot; choosing one raises holstered hands.
    pub fn choose(&mut self, slot: usize) {
        if self.locked {
            return;
        }
        self.current = Some(slot);
        self.holstered = false;
    }
    /// The player's own `+holster`. A locked choice (`disableuseweapon`) keeps it as it is, assumed.
    pub fn toggle_holster(&mut self) {
        if !self.locked {
            self.holstered = !self.holstered;
        }
    }
    /// The field of view the weapon's zoom wants now, horizontal across 4:3, or 0 for none: the
    /// narrower of the aim command's and the zoom stage's.
    pub fn zoom_fov(&self) -> f32 {
        if self.sight > 0. {
            return self.sight;
        }
        let Some(weapon) = self.weapon().filter(|_| !self.holstered && !self.lowering) else { return 0. };
        let aim = if self.aiming { weapon.zoom_fov } else { 0. };
        let mut stage = self.zoom_stage.checked_sub(1).and_then(|s| self.zoom_stages.get(s)).copied().unwrap_or(0.);
        let (widest, narrowest) = weapon.zoom_range;
        if stage > 0. && widest > narrowest && narrowest > 0. {
            stage = stage.clamp(narrowest, widest);
        }
        match (aim > 0., stage > 0.) {
            (true, true) => aim.min(stage),
            (true, false) => aim,
            _ => stage,
        }
    }
    /// A `setzoomstage` event: on to the next of its fields of view, then back to none. (How the
    /// original steps through them isn't in the data; assumed.)
    pub fn step_zoom(&mut self, stages: Vec<f32>) {
        if stages != self.zoom_stages {
            self.zoom_stages = stages;
            self.zoom_stage = 0;
        }
        self.zoom_stage = (self.zoom_stage + 1) % (self.zoom_stages.len() + 1);
    }
    /// An `endzoom` event, or the weapon going away.
    pub fn end_zoom(&mut self) {
        self.zoom_stage = 0;
    }
    /// Shots left in the clip, or in the pool when the weapon has no clip.
    pub fn loaded(&self) -> i32 {
        let Some(weapon) = self.weapon() else { return 0 };
        if weapon.modes[0].clip > 0 {
            self.clips.get(&weapon.name).copied().unwrap_or(0)
        } else {
            self.ammo.get(&weapon.modes[self.mode].ammo).copied().unwrap_or(0)
        }
    }
    /// Out of ammunition for good, clip and pool both: the slot of the next weapon that can still
    /// fire, one that doesn't burst for choice, as the foe may be at arm's length. None while the
    /// weapon out can fire, or refills itself.
    pub fn spare(&self) -> Option<usize> {
        let mode = &self.weapon()?.modes[0];
        let spent = mode.required > 0 && !mode.ammo.is_empty() && mode.regen <= 0. && !self.has_shot(self.weapon()?);
        if spent { self.next_direct().or_else(|| self.next_gun()) } else { None }
    }
    /// A shot left, in the clip or in the pool.
    fn has_shot(&self, w: &PlayerWeapon) -> bool {
        let mode = &w.modes[0];
        self.clips.get(&w.name).copied().unwrap_or(0) + self.ammo.get(&mode.ammo).copied().unwrap_or(0) >= mode.required
    }
    /// The slot of the next weapon after this one that can fire, one that refills itself last.
    pub fn next_gun(&self) -> Option<usize> {
        self.next_that(|_| true)
    }
    /// The same, of those whose shots don't burst: for a foe too close to use the others on.
    pub fn next_direct(&self) -> Option<usize> {
        self.next_that(|w| w.modes[0].burst <= 0.)
    }
    fn next_that(&self, suits: impl Fn(&PlayerWeapon) -> bool) -> Option<usize> {
        let at = self.current?;
        let fires = |w: &PlayerWeapon| w.modes[0].required > 0 && !w.modes[0].ammo.is_empty() && self.has_shot(w) && suits(w);
        let others = || (1..self.weapons.len()).map(|by| (at + by) % self.weapons.len()).filter(|&s| fires(&self.weapons[s]));
        others().find(|&s| self.weapons[s].modes[0].regen <= 0.).or_else(|| others().next())
    }
    fn can_pay(&self, mode: &Mode) -> bool {
        mode.required <= 0 || mode.ammo.is_empty() || self.loaded() >= mode.required
    }
    fn pay(&mut self, mode: &Mode) {
        if mode.required <= 0 || mode.ammo.is_empty() {
            return;
        }
        let Some(weapon) = self.weapon().cloned() else { return };
        if weapon.modes[0].clip > 0 {
            if let Some(clip) = self.clips.get_mut(&weapon.name) {
                *clip -= mode.required;
            }
        } else if let Some(pool) = self.ammo.get_mut(&mode.ammo) {
            *pool -= mode.required;
        }
    }
    /// Refill the clip from the pool. False if it's full or there's nothing to fill it with.
    pub fn reload(&mut self) -> bool {
        let Some(weapon) = self.weapon().cloned() else { return false };
        let size = weapon.modes[0].clip;
        if size <= 0 {
            return false;
        }
        let have = self.clips.get(&weapon.name).copied().unwrap_or(0);
        let pool = self.ammo.entry(weapon.modes[0].ammo.clone()).or_default();
        let fill = (size - have).min(*pool);
        if fill <= 0 {
            return false;
        }
        *pool -= fill;
        self.clips.insert(weapon.name.clone(), have + fill);
        true
    }
    /// Harm that reaches the player: armor takes it first.
    pub fn absorb(&mut self, amount: f32) -> f32 {
        let taken = amount.min(self.armor);
        self.armor -= taken;
        amount - taken
    }
}

fn weapon_path(name: &str) -> String {
    let path = name.replace('\\', "/").to_ascii_lowercase();
    if path.starts_with("models/") {
        path
    } else {
        format!("models/{path}")
    }
}

pub fn give_weapon(world: &mut World, assets: &mut Assets, name: &str) {
    let Some(weapon) = read_weapon(assets, &weapon_path(name)) else {
        *world.unknown.entry(format!("no weapon {name}")).or_default() += 1;
        return;
    };
    let first = world.arsenal.weapons.is_empty();
    let weapon = Rc::new(weapon);
    let label = weapon.name.clone();
    world.arsenal.give(weapon);
    if first {
        world.arsenal.select(&label);
    }
}

/// Commands to `$player`. `None` means it's nothing special, and the general handling applies.
pub fn player_command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let world = &mut *binding.world;
    if id != world.player {
        return None;
    }
    let done = Some(Reply::Value(Value::Float(0.)));
    let a = args.first();
    match name {
        "give" | "giveweapon" => {
            give_weapon(world, binding.assets, &text(a));
            done
        }
        "isplayeronground" => Some(Reply::Value(Value::Float(world.player_grounded as i32 as f32))),
        "use" => {
            let wanted = text(a);
            world.arsenal.select(&wanted);
            done
        }
        // Put the weapon away, or bring it out again.
        "holster" => {
            world.arsenal.holstered = !world.arsenal.holstered;
            done
        }
        // One hand or both (`dual`): ArenaVM's player holds one weapon, so any hand is that one.
        "putawayweapon" | "deactivateweapon" => {
            world.arsenal.holstered = true;
            done
        }
        "disableuseweapon" => {
            world.arsenal.locked = a.is_none() || float(a) != 0.;
            done
        }
        "take" => {
            let wanted = text(a).to_ascii_lowercase();
            let current = world.arsenal.weapon().map(|w| w.name.clone());
            world.arsenal.weapons.retain(|w| w.name != wanted);
            let at = current.and_then(|c| world.arsenal.weapons.iter().position(|w| w.name == c));
            world.arsenal.current = at.or((!world.arsenal.weapons.is_empty()).then_some(0));
            done
        }
        // Get into a turret or other stationary vehicle and work it (see `vehicle.rs`).
        "useentity" => {
            let Some(target) = world.entity_arg(a) else {
                world.missing_targets += 1;
                return done;
            };
            let e = &world.ents[target];
            let yaw = e.keys.get("angle").and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.);
            let model = e.keys.get("model").cloned().unwrap_or_default();
            let path = if model.starts_with("models/") { model } else { format!("models/{model}") };
            let server = binding.assets.read(&path).map(|b| sections(&String::from_utf8_lossy(&b)).server).unwrap_or_default();
            match super::vehicle::Vehicle::from_tiki(target, yaw, &server) {
                Some(mut vehicle) => {
                    vehicle.held_before = world.arsenal.weapon().map(|w| w.name.clone());
                    if !vehicle.weapon.is_empty() {
                        give_weapon(world, binding.assets, &vehicle.weapon.clone());
                        let name = world.arsenal.weapons.last().map(|w| w.name.clone()).unwrap_or_default();
                        world.arsenal.select(&name);
                        vehicle.given = Some(name);
                    }
                    world.vehicle = Some(vehicle);
                }
                None => *world.unknown.entry(format!("useentity on {path}")).or_default() += 1,
            }
            done
        }
        "freeinventory" => {
            world.arsenal.weapons.clear();
            world.arsenal.current = None;
            done
        }
        "ammo" => {
            let pool = world.arsenal.ammo.entry(text(a).to_ascii_lowercase()).or_default();
            *pool = (*pool + float(args.get(1)) as i32).clamp(0, MAX_AMMO);
            done
        }
        "health" => {
            world.player_health = float(a).clamp(0., 100.);
            done
        }
        "armor" => {
            world.arsenal.armor = float(a).clamp(0., 100.);
            done
        }
        "immobilize" => {
            world.arsenal.immobile = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "nodamage" => {
            world.arsenal.no_damage = true;
            done
        }
        "takedamage" => {
            world.arsenal.no_damage = false;
            done
        }
        "gethealth" => Some(Reply::Value(Value::Float(world.player_health))),
        "loadobjectives" => {
            world.objectives.load(binding.assets, &text(a));
            done
        }
        "setobjectiveshow" => {
            world.objectives.show(&text(a), float(args.get(1)) != 0.);
            done
        }
        "setobjectivecomplete" => {
            world.objectives.complete(&text(a), float(args.get(1)) != 0.);
            done
        }
        "setobjectivefailed" => {
            world.objectives.fail(&text(a), float(args.get(1)) != 0.);
            done
        }
        "missionfailed" => {
            world.mission_failed = true;
            done
        }
        "playerdeaththread" => {
            world.death_thread = text(a);
            done
        }
        _ => None,
    }
}

/// Keep the hands on screen in step with the weapon in use and the view. A change of weapon puts
/// the old hands away with their `putaway` clip before the new ones come up with `raise`.
pub fn tick_view(world: &mut World, assets: &mut Assets, dt: f32, show: bool) {
    let wanted = world.arsenal.weapon().map(|w| w.view.clone()).unwrap_or_default();
    let wanted = if show && !world.arsenal.holstered { wanted } else { String::new() };
    let clips = world.rules.clips;
    if wanted == world.arsenal.view_name && world.arsenal.lowering {
        // Changed back before the old weapon was away: bring it up again.
        world.arsenal.lowering = false;
        let length = play_view(world, assets, world.arsenal.view_ent, clips.raise, false);
        world.arsenal.ready_at = world.time + length;
    }
    if wanted != world.arsenal.view_name {
        world.arsenal.end_zoom();
        let old = world.arsenal.view_ent;
        if show && !world.arsenal.lowering && old.is_some() {
            world.arsenal.lowering = true;
            world.arsenal.firing = None;
            world.arsenal.charging = None;
            let length = play_view(world, assets, old, clips.lower, false);
            world.arsenal.ready_at = world.time + length;
        }
        if !show || !world.arsenal.lowering || world.time >= world.arsenal.ready_at {
            world.arsenal.lowering = false;
            if let Some(old) = world.arsenal.view_ent.take() {
                world.ents[old].removed = true;
            }
            world.arsenal.view_name = wanted.clone();
            if !wanted.is_empty() {
                if let Some(rig) = super::acting::rig_for(world, assets, &wanted) {
                    let id = world.add_named(Ent { class: "viewmodel".into(), solid: false, ..Default::default() });
                    super::acting::give_body(world, assets, id, rig, 1., clips.raise.first().copied());
                    world.arsenal.view_ent = Some(id);
                    // Ready when `raise` says so with its `ready` event, or when it ends.
                    let length = play_view(world, assets, Some(id), clips.raise, false);
                    world.arsenal.ready_at = world.time + if length > 0. { length } else { 0.5 };
                }
            }
        }
    }
    // A view mode lasts while the weapon that shows it is out.
    if world.arsenal.weapon().is_none_or(|w| !w.view_modes.contains(&world.view_mode)) || !show || world.arsenal.holstered {
        world.view_mode.clear();
    }
    let regen_per_second = world.arsenal.weapon().map_or(0., |w| w.modes[0].regen);
    if regen_per_second > 0. && world.arsenal.firing.is_none() {
        world.arsenal.regen += regen_per_second * dt;
        if world.arsenal.regen >= 1. {
            let whole = world.arsenal.regen.floor();
            world.arsenal.regen -= whole;
            if let Some(ammo) = world.arsenal.weapon().map(|w| w.modes[0].ammo.clone()) {
                let pool = world.arsenal.ammo.entry(ammo).or_default();
                *pool = (*pool + whole as i32).min(MAX_AMMO);
            }
        }
    }
    let held = std::mem::take(&mut world.arsenal.held);
    let view = world.arsenal.view_ent;
    if std::mem::take(&mut world.arsenal.dry) {
        // Out part way through a held mode: the phaser drops to its weak beam; others reload.
        if let Some(mode) = world.arsenal.firing.filter(|_| world.arsenal.mode < 2) {
            if play_view(world, assets, view, clips.empty[usize::from(mode != 0)], true) > 0. {
                world.arsenal.mode = 2;
            } else {
                world.arsenal.firing = None;
                if !reload_view(world, assets) {
                    play_view(world, assets, view, &["idle"], true);
                }
            }
        }
    }
    if !held {
        // Letting go ends a held firing clip, and fires a charged one.
        if world.arsenal.firing.take().is_some() {
            play_view(world, assets, view, &["idle"], true);
        }
        if let Some((mode, since)) = world.arsenal.charging.take() {
            release_charge(world, assets, mode, world.time - since);
        }
    }
    let Some(id) = world.arsenal.view_ent else { return };
    // ARENAVM_TRACE_WEAPON: print each clip the hands start, with the ammunition left.
    if std::env::var_os("ARENAVM_TRACE_WEAPON").is_some() {
        let clip = world.ents[id].actor.as_ref().and_then(|a| a.body.as_ref()).map_or(String::new(), |t| t.name.clone());
        if clip != world.arsenal.traced {
            println!("weapon {:7.2} {} clip {clip} loaded {} view mode {:?} of {:?}", world.time, world.arsenal.view_name, world.arsenal.loaded(), world.view_mode, world.view_modes);
            world.arsenal.traced = clip;
        }
    }
    let (eye, rotation) = (world.arsenal.eye, world.arsenal.rotation);
    let charging = world.arsenal.charging.is_some();
    // Looking through a zoom's scope, the hands are out of sight.
    let scoped = world.arsenal.zoom_fov() > 0.;
    let e = &mut world.ents[id];
    e.origin = eye;
    e.rotation = rotation;
    e.hidden = scoped;
    if let Some(actor) = &mut e.actor {
        if actor.body.as_ref().is_none_or(|t| t.done() && !t.looping) {
            let charged = charging && clips.charge_idle.iter().any(|&clip| actor.play(assets, clip, true));
            if !charged {
                actor.play(assets, "idle", true);
            }
        }
    }
}

/// The trigger is held on one mode. Plays the firing clip; the clip's `shoot` event, or this if it
/// has none, lets the shot go. A `loopfire` mode keeps its clip going while the trigger is held;
/// a mode with a charge time charges until it is let go.
pub fn pull_trigger(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, mode: usize) {
    if world.cinematic || world.cin_run.is_some() {
        return;
    }
    world.arsenal.held = true;
    if world.arsenal.holstered {
        return;
    }
    if let Some(arms) = world.rules.arms {
        return (arms.fire)(world, assets, solid, mode);
    }
    if world.arsenal.firing.is_some() || world.arsenal.charging.is_some() || world.time < world.arsenal.ready_at {
        return;
    }
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    // Not until the hands for this weapon are up.
    if world.arsenal.lowering || (world.arsenal.view_name != weapon.view && !weapon.view.is_empty()) {
        return;
    }
    let spec = &weapon.modes[mode];
    let fires = spec.bullet || spec.melee || spec.trigger || !spec.projectile_path.is_empty();
    if !fires && !spec.loopfire {
        return;
    }
    let clips = world.rules.clips;
    world.arsenal.mode = mode;
    let view = world.arsenal.view_ent;
    // A broken weapon plays its firing clip's `_broken` twin and nothing leaves it (gamex86.dll
    // `0x10346998`).
    if world.broken.contains(&weapon.name) {
        let length = play_view(world, assets, view, clips.broken[usize::from(mode != 0)], false);
        world.arsenal.ready_at = world.time + length.max(0.3);
        return;
    }
    let empty = clips.empty[usize::from(mode != 0)];
    if !world.arsenal.can_pay(spec) {
        if reload_view(world, assets) {
            return;
        }
        // The phaser fires a weak beam with no ammunition; others click.
        if spec.loopfire && play_view(world, assets, view, empty, true) > 0. {
            world.arsenal.firing = Some(mode);
            world.arsenal.mode = 2;
        } else {
            play_view(world, assets, view, empty, false);
            world.arsenal.ready_at = world.time + 0.4;
        }
        return;
    }
    if spec.max_charge > 0. && play_view(world, assets, view, clips.charge, false) > 0. {
        world.arsenal.charging = Some((mode, world.time));
        return;
    }
    let names = clips.fire[usize::from(mode != 0)];
    if spec.loopfire {
        // A clip that hands on to another when it ends (`last anim ...`) isn't looped itself.
        let hands_on = clip_hands_on(world, view, names);
        if play_view(world, assets, view, names, !hands_on) > 0. {
            world.arsenal.firing = Some(mode);
        } else {
            world.arsenal.ready_at = world.time + 0.1;
        }
        world.arsenal.shots += 1;
        if fires && !view_shoots(world) {
            shoot(world, assets, solid, None);
        }
        return;
    }
    let length = play_view(world, assets, view, names, false);
    world.arsenal.ready_at = world.time + if length > 0. { length } else { 0.3 };
    if spec.melee {
        world.arsenal.swing_until = world.arsenal.ready_at;
    }
    world.arsenal.pay(spec);
    world.arsenal.shots += 1;
    if !view_shoots(world) {
        shoot(world, assets, solid, None);
    }
}

/// A puzzle is being worked with Use held: the item it needs (`puzzleobject_itemtouse`, the
/// tricorder) comes out and scans it, with its scan's clips and sounds, for as long as it runs.
/// It stays out afterwards: gamex86.dll's use handler (`0x102d3ee8`) sends the player a plain `use`
/// of the item, and its solved, cancelled and failed handlers don't touch the weapon. There Use only
/// draws the item, and scanning with it works the puzzle; doing both while Use is held is ours. Only
/// while Use is held: a scan the player's fire started is theirs to hold.
pub fn work_puzzle(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, using_held: bool) {
    if !using_held {
        return;
    }
    let Some((id, _)) = world.puzzle else { return };
    let Some(item) = world.ents[id].key("puzzleobject_itemtouse").map(str::to_owned) else { return };
    let Some(slot) = world.arsenal.item_slot(&item) else { return };
    if world.arsenal.current != Some(slot) || world.arsenal.holstered {
        world.arsenal.choose(slot);
    }
    pull_trigger(world, assets, solid, 0);
}

/// A charged mode was let go: fire it, with the clip that goes with it.
fn release_charge(world: &mut World, assets: &mut Assets, mode: usize, held_for: f32) {
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let view = world.arsenal.view_ent;
    let names = world.rules.clips.release[usize::from(mode != 0)];
    let length = play_view(world, assets, view, names, false);
    world.arsenal.ready_at = world.time + if length > 0. { length } else { 0.3 };
    if weapon.modes[mode].melee {
        world.arsenal.swing_until = world.arsenal.ready_at;
    }
    world.arsenal.mode = mode;
    // gamex86.dll `0x10347384`.
    world.arsenal.charge = (held_for / weapon.modes[mode].max_charge.max(0.001)).clamp(0., 1.);
    world.arsenal.pay(&weapon.modes[mode]);
    world.arsenal.shots += 1;
    if !view_shoots(world) {
        shoot(world, assets, None, None);
    }
}

/// The tricorder's `changemode`: on to the next of its view modes the scripts have made
/// available, then back to none.
pub fn change_view_mode(world: &mut World) {
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let usable = weapon.view_modes.iter().filter(|m| *m != "normal" && world.view_modes.contains(m)).cloned().collect::<Vec<_>>();
    let at = usable.iter().position(|m| *m == world.view_mode);
    world.night_vision = false;
    world.view_mode = match at {
        Some(i) => usable.get(i + 1).cloned().unwrap_or_default(),
        None => usable.first().cloned().unwrap_or_default(),
    };
}

/// Reload with the hands' reload clip. False if there was nothing to reload.
pub fn reload_view(world: &mut World, assets: &mut Assets) -> bool {
    if world.arsenal.firing.is_some() || world.arsenal.lowering || !world.arsenal.reload() {
        return false;
    }
    let view = world.arsenal.view_ent;
    let length = play_view(world, assets, view, world.rules.clips.reload, false);
    world.arsenal.ready_at = world.time + length.max(0.5);
    true
}

/// The clip now playing on the hands lets shots go by its own `shoot` events.
fn view_shoots(world: &World) -> bool {
    let view = world.arsenal.view_ent;
    view.and_then(|v| world.ents[v].actor.as_ref()).and_then(|a| a.body.as_ref()).is_some_and(|t| t.events.iter().any(|e| e.command == "shoot"))
}

/// Whether the first of these clips the hands have ends by starting another.
fn clip_hands_on(world: &World, view: Option<usize>, names: &[&str]) -> bool {
    let Some(actor) = view.and_then(|v| world.ents[v].actor.as_ref()) else { return false };
    names
        .iter()
        .find_map(|n| actor.rig.clips.get(*n))
        .is_some_and(|c| c.events.iter().any(|e| e.command == "anim" && e.when == crate::arena::actors::rig::When::Last))
}

fn play_view(world: &mut World, assets: &mut Assets, view: Option<usize>, names: &[&str], looping: bool) -> f32 {
    let Some(actor) = view.and_then(|v| world.ents[v].actor.as_mut()) else { return 0. };
    for name in names {
        if actor.play(assets, name, looping) {
            return actor.clip_length(assets, name).unwrap_or(0.);
        }
    }
    0.
}

/// What a ray from the eye meets first: how far along, and which entity if it can be hurt.
pub fn trace(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, skip: usize) -> (f32, Option<usize>) {
    let mut best = range;
    if let Some(solid) = solid {
        let hit = solid.shot_sweep(from, from + direction * range, Vec3::splat(0.5));
        if hit.fraction < 1. {
            best = range * hit.fraction;
        }
    }
    let mut who = None;
    for (id, e) in world.ents.iter().enumerate() {
        if e.removed || (e.hidden && !e.takes_shots_unseen()) || e.lets_shots_by() || world.one_body(id, skip) {
            continue;
        }
        let bounds = match &e.actor {
            Some(actor) if actor.rig.is_actor() && actor.health > 0. => (e.origin + vec3(-16., -16., 0.), e.origin + vec3(16., 16., 80.)),
            _ => {
                let Some(hull) = e.damage_bounds(world) else { continue };
                hull
            }
        };
        // A solid thing stops the world sweep a hair before its own box; that is a hit on it. A
        // shootable volume set into a surface (a crack in a wall) is hit by a shot that meets the
        // surface within 48 units of it (assumed; training3's cracks sit 33 units behind their rock).
        let margin = if e.volume.is_some() { 48. } else { 2. };
        // The original's shots look for the body as it is drawn, not its box (`usebbox` turns that
        // off; nothing in the data does): m5l1b's queen stands three times her size. The box
        // everyone had before still counts too, for those not drawn yet.
        let drawn = e.actor.as_ref().filter(|a| a.rig.is_actor()).and_then(|a| {
            let back = e.rotation.inverse();
            a.drawn_hit(back * (from - e.origin), back * direction)
        });
        let boxed = ray_box(from, direction, bounds.0, bounds.1);
        if let Some(t) = [drawn, boxed].into_iter().flatten().reduce(f32::min) {
            if t < best + margin && who.is_none_or(|_| t < best) {
                best = t;
                who = Some(id);
            }
        }
    }
    (best, who)
}

/// Whether a swing from `from` meets this box: a box `width` and `height` either way, carried
/// `length` along (gamex86.dll `0x103508a8`). Only the middle line stops at a wall (`0x10350a90`), so
/// a wide swing takes in whoever stands just behind a thin one, as in the game. How far along it does.
pub fn swing_meets(from: Vec3, direction: Vec3, length: f32, width: f32, height: f32, bounds: (Vec3, Vec3)) -> Option<f32> {
    let half = vec3(width, width, height);
    ray_box(from, direction, bounds.0 - half, bounds.1 + half).filter(|t| *t <= length)
}

/// How far a swing goes before the world stops it.
pub fn swing_room(solid: Option<&Solid>, from: Vec3, direction: Vec3, length: f32) -> f32 {
    solid.map_or(length, |s| length * s.shot_sweep(from, from + direction * length, Vec3::splat(0.5)).fraction.min(1.))
}

/// Everyone and everything breakable the player's swing takes in, and where it meets each.
#[allow(clippy::too_many_arguments)]
fn struck(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, length: f32, width: f32, height: f32, skip: usize) -> Vec<(usize, Vec3)> {
    // What can be broken is often solid itself, so the world's stop is a little short of it.
    let room = (swing_room(solid, from, direction, length) + 2.).min(length);
    let mut out = Vec::new();
    for (id, e) in world.ents.iter().enumerate() {
        if e.removed || (e.hidden && !e.takes_shots_unseen()) || e.lets_shots_by() || world.one_body(id, skip) {
            continue;
        }
        let bounds = match &e.actor {
            Some(actor) if actor.rig.is_actor() && actor.health > 0. => (e.origin + vec3(-16., -16., 0.), e.origin + vec3(16., 16., 80.)),
            _ => match e.damage_bounds(world) {
                Some(hull) => hull,
                None => continue,
            },
        };
        if let Some(t) = swing_meets(from, direction, room, width, height, bounds) {
            out.push((id, from + direction * t));
        }
    }
    out
}

/// How far the tricorder's scan reaches. Not in the data; assumed.
pub const SCAN_RANGE: f32 = 640.;

/// What the player's scan is on: the scanner's fire held (its `scanstart` clip running) and the
/// nearest unsolved puzzle in its sights, or failing that the nearest thing with a gameplay
/// archetype. A thing's box is
/// its `setsize`, its brush model, or 32 units round its origin for a placed model; a puzzle with
/// neither, 16 units round it (both assumed).
pub fn scan_target(world: &World, solid: Option<&Solid>) -> Option<usize> {
    let weapon = world.arsenal.weapon()?;
    if !weapon.scanner || world.arsenal.firing != Some(0) {
        return None;
    }
    let (from, direction) = (world.arsenal.eye, world.arsenal.forward);
    let wall = solid.map_or(SCAN_RANGE, |solid| {
        let hit = solid.shot_sweep(from, from + direction * SCAN_RANGE, Vec3::splat(0.5));
        SCAN_RANGE * hit.fraction
    });
    let mut best: Option<((bool, f32), usize)> = None;
    for (id, e) in world.ents.iter().enumerate() {
        if e.removed || e.hidden || id == world.player {
            continue;
        }
        let puzzle = world.puzzle_open(id);
        let described = e.key("archetype").and_then(|a| world.gameplay.object(a)).is_some_and(|o| o.text("description1").is_some());
        if !puzzle && !described {
            continue;
        }
        let Some(bounds) = scan_box(world, id) else { continue };
        // A puzzle in the sights comes before a description of what stands in front of it.
        if let Some(t) = ray_box(from, direction, bounds.0, bounds.1).filter(|t| *t <= wall + 1.) {
            let rank = (!puzzle, t);
            if best.is_none_or(|(b, _)| rank.0 < b.0 || (rank.0 == b.0 && t < b.1)) {
                best = Some((rank, id));
            }
        }
    }
    best.map(|(_, id)| id)
}

/// The box a scan finds a placed thing by.
pub fn scan_box(world: &World, id: usize) -> Option<(Vec3, Vec3)> {
    let e = &world.ents[id];
    let shift = e.origin - e.start_origin;
    let drawn = || e.solid_shape().and_then(|c| c.extent());
    Some(match (e.size, e.model.and_then(|m| world.model_bounds.get(m))) {
        (Some((min, max)), _) => (e.origin + min, e.origin + max),
        (None, Some((min, max))) => (*min + shift, *max + shift),
        (None, None) if e.actor.is_none() && drawn().is_some() => drawn()?,
        (None, None) if e.key("model").is_some() => (e.origin - Vec3::splat(32.), e.origin + Vec3::splat(32.)),
        (None, None) if world.puzzle_open(id) => (e.origin - Vec3::splat(16.), e.origin + Vec3::splat(16.)),
        _ => return None,
    })
}

/// Distance along a ray to where it enters a box, if it does.
pub fn ray_box(from: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let (mut near, mut far) = (0f32, f32::INFINITY);
    for axis in 0..3 {
        if direction[axis].abs() < 1e-6 {
            if from[axis] < min[axis] || from[axis] > max[axis] {
                return None;
            }
            continue;
        }
        let a = (min[axis] - from[axis]) / direction[axis];
        let b = (max[axis] - from[axis]) / direction[axis];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
    }
    (near <= far).then_some(near)
}

/// Let the player's shot go, in the mode last pulled or the one a clip's `shoot MODEn` names. A
/// held (`loopfire`) mode pays for each shot here; one that can't drops to the phaser's
/// no-ammunition clip and mode, if it has them.
pub fn shoot(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, named: Option<&str>) {
    let Some(weapon) = world.arsenal.weapon().cloned() else { return };
    let index = match named.map(str::to_ascii_lowercase).as_deref() {
        Some("mode1") => 0,
        Some("mode2") => 1,
        Some("mode3") => 2,
        _ => world.arsenal.mode,
    };
    let mut mode = weapon.modes[index].clone();
    if mode.extra > 0. {
        mode.damage += macroquad::rand::gen_range(0., mode.extra);
    }
    world.shot_noise(world.player);
    if mode.loopfire && index < 2 {
        if !world.arsenal.can_pay(&mode) {
            // The hands' clip can't be changed from inside its own event; `tick_view` does it.
            world.arsenal.dry = true;
            return;
        }
        world.arsenal.pay(&mode);
    }
    if mode.trigger {
        let (player, now) = (world.player, world.time);
        for shot in world.flying.iter_mut().filter(|s| s.owner == player && s.round.triggered) {
            shot.goes_off = Some(now);
        }
        return;
    }
    if !mode.bullet && !mode.melee && mode.projectile_path.is_empty() {
        return;
    }
    world.kick_view(mode.kick, if weapon.kick_limit > 0. { weapon.kick_limit } else { super::quake::KICK_LIMIT });
    let (eye, forward) = (world.arsenal.eye, world.arsenal.forward);
    let player = world.player;
    if !mode.projectile_path.is_empty() {
        let charge = if mode.max_charge > 0. { world.arsenal.charge } else { 1. };
        send(world, assets, &mode.projectile(charge), eye + forward * 24., forward, player, None, charge);
        return;
    }
    let range = if mode.swing.z > 0. { mode.swing.z } else if mode.melee { mode.range.max(96.) } else if mode.range > 0. { mode.range } else { 4096. };
    // Each bullet goes its own way; what one shot does to the same target lands as one harm.
    let mut hits: Vec<(usize, f32, Vec3)> = Vec::new();
    let mut shown = (eye + forward * range, false);
    let bullets = if mode.bullet { mode.bullets.max(1) } else { 1 };
    for _ in 0..bullets {
        let aim = stray(forward, mode.spread, range);
        let (mut reach, mut who) = trace(world, solid, eye, aim, range, player);
        if let Some((t, shot)) = shot_in_the_way(world, eye, aim, reach).filter(|_| mode.bullet) {
            (reach, who) = (t, None);
            shot_down(world, shot, mode.damage, player);
        }
        let at = eye + aim * reach;
        if who.is_some() || !shown.1 {
            shown = (at, who.is_some());
        }
        if mode.melee {
            // Whoever the swing takes in, not only what is in the middle of the view.
            for (target, at) in struck(world, solid, eye, forward, range, mode.swing.x, mode.swing.y, player) {
                shown = (at, true);
                hits.push((target, mode.damage, at));
            }
        } else if let Some(target) = who {
            match hits.iter_mut().find(|(id, ..)| *id == target) {
                Some((_, damage, point)) => (*damage, *point) = (*damage + mode.damage, at),
                None => hits.push((target, mode.damage, at)),
            }
        }
    }
    // The firing clip's own effects (beams, flashes, impacts) show the shot; they read it here.
    if let Some(view) = world.arsenal.view_ent {
        world.fx.shot = Some(super::fx::Shot { owner: view, from: eye, to: shown.0, hit: shown.1, time: world.time });
    } else if !mode.melee {
        let muzzle = eye + forward * 24. + world.arsenal.rotation * vec3(0., -6., -8.);
        world.tracers.push((muzzle, shown.0, world.time + 0.06));
    }
    world.arsenal.hits += !hits.is_empty() as u32;
    for (target, damage, at) in hits {
        world.hurt_at(target, damage, Some(player), &mode.means, Some(at));
    }
}

/// The projectile someone else sent up that a shot meets within `range`, and how far along. Those
/// that take damage can be shot unless their definition says not (gamex86.dll `proj_NotShootable`,
/// `0x1035c318`).
pub fn shot_in_the_way(world: &World, from: Vec3, direction: Vec3, range: f32) -> Option<(f32, usize)> {
    let flying = world.flying.iter().enumerate().filter(|(_, s)| s.health > 0. && s.owner != world.player);
    let met = flying.filter_map(|(i, s)| Some((ray_box(from, direction, s.at + s.round.size.0, s.at + s.round.size.1)?, i)));
    met.filter(|(t, _)| *t < range).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Shoot at a projectile in the air. Once its health is gone it goes off where it is, and what
/// that does is whoever shot it's doing (gamex86.dll `0x1035aef8`).
pub fn shot_down(world: &mut World, shot: usize, damage: f32, by: usize) {
    let shot = &mut world.flying[shot];
    shot.health -= damage;
    if shot.health <= 0. {
        shot.owner = by;
    }
}

/// Which way a bullet goes: at the end of its range it may be up to `spread` units off, across and
/// up, evenly (gamex86.dll BulletAttack `0x103543c8`).
pub fn stray(ahead: Vec3, spread: Vec2, range: f32) -> Vec3 {
    let across = ahead.cross(Vec3::Z).normalize_or(Vec3::X);
    let up = across.cross(ahead);
    let off = |amount: f32| if amount > 0. { macroquad::rand::gen_range(-amount, amount) / range.max(1.) } else { 0. };
    (ahead + across * off(spread.x) + up * off(spread.y)).normalize_or_zero()
}

/// How fast things in the air fall: the level's own gravity (gamex86.dll reads
/// `sv_currentGravity`, `0x101de2c6`).
pub fn falling(world: &World) -> f32 {
    world.gravity.filter(|g| *g > 0.).unwrap_or(crate::movement::GRAVITY)
}

/// Send a projectile on its way at its own speed.
pub fn launch(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, direction: Vec3, owner: usize) {
    launch_at(world, assets, path, from, direction, owner, None);
}

/// Send a projectile on its way, at `speed` when the shooter gives it one.
pub fn launch_at(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, direction: Vec3, owner: usize, speed: Option<f32>) {
    send(world, assets, path, from, direction, owner, speed, 1.);
}

/// How fast a projectile leaves, charged from 0 to 1: the speed its definition or the shooter
/// gives, and as fast as the shooter is going that way (gamex86.dll `0x10352f6e`).
fn parting(round: &Round, direction: Vec3, speed: Option<f32>, charge: f32, going: Vec3) -> Vec3 {
    let own = round.uncharged.map_or(round.speed, |least| least + (round.speed - least) * charge);
    let speed = speed.filter(|s| *s > 0.).unwrap_or(own).max(1.);
    let with = if round.own_speed { 0. } else { going.dot(direction).max(0.) };
    direction * (speed + with) + round.lift
}

/// How far the player's gun in hand bursts round what it hits.
pub fn burst(world: &World) -> f32 {
    world.arsenal.weapon().map_or(0., |w| w.modes[0].burst)
}

#[allow(clippy::too_many_arguments)]
fn send(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, direction: Vec3, owner: usize, speed: Option<f32>, charge: f32) {
    let key = path.to_ascii_lowercase();
    let round = match world.rounds.get(&key) {
        Some(round) => round.clone(),
        None => {
            let round = read_round(assets, &key);
            world.rounds.insert(key, round.clone());
            round
        }
    };
    let Some(round) = round else { return };
    let time = world.time;
    world.fx.next_flying += 1;
    let id = world.fx.next_flying;
    let shown = super::fx::launch(world, assets, path, id, from, direction);
    // Only the player's own speed is passed on; the original adds any shooter's.
    let going = if owner == world.player { world.player_velocity } else { Vec3::ZERO };
    let life = round.life.unwrap_or(LIFE);
    world.flying.push(Flying {
        id,
        shown,
        at: from,
        velocity: parting(&round, direction, speed, charge, going),
        damage: round.direct,
        health: round.health,
        round,
        owner,
        dies: time + life.max(0.) + 10.,
        goes_off: Some(time + life),
        told: false,
        rests: None,
        seek: Default::default(),
    });
}

/// How a thing thrown up at `angle` degrees gets from one point to another under `gravity`: the
/// velocity it starts with and its time in the air (gamex86.dll `0x10211790`). `None` where that
/// angle never gets there.
pub fn lob(from: Vec3, to: Vec3, angle: f32, gravity: f32) -> Option<(Vec3, f32)> {
    let across = (to - from).with_z(0.);
    let rise = across.length() * angle.to_radians().tan();
    let squared = 2. * (rise - (to.z - from.z)) / gravity;
    (gravity > 0. && squared > 1e-4).then(|| {
        let time = squared.sqrt();
        ((across + Vec3::Z * rise) / time, time)
    })
}

/// Lob a projectile at a point, going up at `angle` degrees. It goes off after `fuse` seconds, or
/// when it's due there (gamex86.dll `0x101ddfcc`). One that doesn't fall goes straight.
pub fn launch_lobbed(world: &mut World, assets: &mut Assets, path: &str, from: Vec3, to: Vec3, owner: usize, angle: f32, fuse: Option<f32>) {
    let before = world.flying.len();
    launch(world, assets, path, from, (to - from).normalize_or_zero(), owner);
    let (now, falls) = (world.time, falling(world));
    let Some(shot) = world.flying.get_mut(before) else { return };
    let way = lob(from, to, angle, shot.round.gravity * falls);
    if let Some((velocity, _)) = way {
        shot.velocity = velocity;
    }
    if let Some(time) = fuse.or(way.map(|w| w.1)) {
        shot.goes_off = Some(now + time);
        shot.dies = now + time + 10.;
    }
}

/// How far ahead a projectile gives warning, how long after its launch, and how near one that
/// warns (`notifyactors`) has to pass; how far off a melee swing is seen coming (gamex86.dll
/// `0x10352cac`, `0x100f2840`, `0x1035ac24`, `0x100f228c`).
const WARN_AHEAD: f32 = 1000.;
const WARN_AFTER: f32 = 0.1;
const WARN_NEAR: f32 = 192.;
const SWING_REACH: f32 = 160.;

/// Tell characters of what's in the air: the one each projectile was launched at, once, and those
/// a hostile one that warns is near.
fn warn(world: &mut World, solid: Option<&Solid>) {
    let mut flying = std::mem::take(&mut world.flying);
    for shot in &mut flying {
        if !std::mem::replace(&mut shot.told, true) {
            let (_, who) = trace(world, solid, shot.at, shot.velocity.normalize_or_zero(), WARN_AHEAD, shot.owner);
            let when = world.time + WARN_AFTER;
            if let Some(brain) = who.and_then(|id| world.ents[id].actor.as_mut()).and_then(|a| a.brain.as_mut()) {
                brain.incoming = Some((shot.id, when));
            }
        }
        if !shot.round.warns {
            continue;
        }
        for id in 0..world.ents.len() {
            let e = &world.ents[id];
            if e.removed || e.origin.distance(shot.at) >= WARN_NEAR {
                continue;
            }
            let Some(kind) = e.actor.as_ref().filter(|a| a.ai && a.health > 0.).map(|a| a.actor_type.clone()) else { continue };
            if super::brain::hostile(world, &kind, shot.owner) {
                if let Some(brain) = world.ents[id].actor.as_mut().and_then(|a| a.brain.as_mut()) {
                    brain.projectile_close = true;
                }
            }
        }
    }
    world.flying = flying;
}

/// Whether a line of `range` from `from` meets the character `who` before anything else. Its own
/// body is measured here: while it thinks, its actor isn't in the world for `trace` to find.
fn meets(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, who: usize, skip: usize) -> Option<f32> {
    let feet = world.ents[who].origin;
    let at = ray_box(from, direction, feet + vec3(-16., -16., 0.), feet + vec3(16., 16., 80.)).filter(|t| *t <= range)?;
    let (reach, first) = trace(world, solid, from, direction, range, skip);
    (at <= reach || first == Some(who)).then_some(at)
}

/// Whether a line of `range` from `from` meets `target` before anything else, passing `skip` by.
pub fn meets_first(world: &World, solid: Option<&Solid>, from: Vec3, direction: Vec3, range: f32, target: usize, skip: usize) -> bool {
    let (reach, first) = trace(world, solid, from, direction, range, skip);
    if target != world.player {
        return first == Some(target);
    }
    let feet = world.ents[target].origin;
    let (lo, mut hi) = super::brain::TARGET_BOX;
    if solid.is_some_and(Solid::crouched) {
        hi.z = crate::games::active().crouched_body;
    }
    ray_box(from, direction, feet + lo, feet + hi).is_some_and(|t| t <= reach)
}

/// Whether the projectile `shot` is still in the air and will hit `who` as it is heading, `within`
/// seconds if that's asked.
pub fn bears_on(world: &World, solid: Option<&Solid>, shot: u64, who: usize, within: Option<f32>) -> bool {
    let Some(shot) = world.flying.iter().find(|f| f.id == shot) else { return false };
    let speed = shot.velocity.length().max(1.);
    meets(world, solid, shot.at, shot.velocity / speed, WARN_AHEAD, who, shot.owner).is_some_and(|t| within.is_none_or(|w| t / speed <= w))
}

/// Whether the player is swinging a melee weapon at `who`. Only the player's swings are marked in
/// the data (`meleeattackstart` in Munro's torso states); one lasts until the weapon is ready again
/// (assumed).
pub fn swing_reaches(world: &World, solid: Option<&Solid>, who: usize) -> bool {
    let a = &world.arsenal;
    world.time < a.swing_until && meets(world, solid, a.eye, a.forward, SWING_REACH, who, world.player).is_some()
}

/// How far along its way a projectile meets the player's body, if it does. The player's own and
/// their side's pass by, as their side's bullets do (assumed).
pub(super) fn reaches_player(world: &World, owner: usize, at: Vec3, direction: Vec3) -> Option<f32> {
    let ours = owner == world.player || world.ents.get(owner).and_then(|e| e.actor.as_ref()).is_some_and(|a| matches!(a.actor_type.as_str(), "teammate" | "friend"));
    let feet = world.ents.get(world.player)?.origin;
    if let Some(body) = super::fighters::body_for(world, owner) {
        return body.and_then(|(lo, hi)| ray_box(at, direction, lo, hi));
    }
    let (lo, hi) = super::brain::TARGET_BOX;
    (!ours).then(|| ray_box(at, direction, feet + lo, feet + hi)).flatten()
}

/// A muzzle, or a creature's mouth, can reach through a wall or a shut door its owner stands
/// against (m4l1a's lurkers). What has just been launched starts on the owner's side of it (assumed).
fn keep_behind_walls(world: &mut World, solid: Option<&Solid>) {
    let Some(solid) = solid else { return };
    let mut flying = std::mem::take(&mut world.flying);
    for shot in flying.iter_mut().filter(|s| !s.told) {
        // Turrets and the like stand in their own solid shapes.
        if shot.owner != world.player && world.ents.get(shot.owner).is_none_or(|e| e.actor.is_none()) {
            continue;
        }
        let body = world.middle_of(shot.owner);
        let way = solid.shot_sweep(body, shot.at, Vec3::ZERO);
        if !way.start_solid && way.fraction < 1. {
            let reach = (body.distance(shot.at) * way.fraction - 1.).max(0.);
            shot.at = body + (shot.at - body).normalize_or_zero() * reach;
        }
    }
    world.flying = flying;
}

/// Ground this level lets a bouncing thing come to rest, once it is this slow (gamex86.dll
/// `0x10210a0d`).
const FLAT: f32 = 0.7;
const STILL: f32 = 10.;

/// The speed of something that bounces off a surface facing `face`: half of what went into the
/// surface comes back, and `factor` of the whole is kept (gamex86.dll `0x10210e0d`, `0x10356004`).
fn bounced(velocity: Vec3, face: Vec3, factor: f32) -> Vec3 {
    (velocity - face * 1.5 * velocity.dot(face)) * if factor > 0. { factor } else { 1. }
}

/// Move what's in the air, and let it go off when it hits something.
pub fn tick_flying(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, dt: f32) {
    let now = world.time;
    keep_behind_walls(world, solid);
    warn(world, solid);
    let mut flying = std::mem::take(&mut world.flying);
    let mut blasts = Vec::new();
    let mut knocks = Vec::new();
    let pull = falling(world);
    flying.retain_mut(|shot| {
        if shot.round.health > 0. && shot.health <= 0. {
            blasts.push((shot.at, None, shot.damage, shot.round.clone(), shot.owner, None, shot.velocity.normalize_or_zero()));
            return false;
        }
        if let Some(since) = shot.rests {
            if now - since >= shot.round.settles {
                if let Some((explosion, splash, radius)) = shot.round.on_ground.take() {
                    (shot.round.explosion, shot.round.splash, shot.round.radius) = (explosion, splash, radius);
                }
            }
            // Someone walks into it.
            let who = trace(world, None, shot.at, Vec3::Z, 1., shot.owner).1.or_else(|| reaches_player(world, shot.owner, shot.at, Vec3::Z).filter(|t| *t <= 1.).map(|_| world.player));
            if who.is_none() && shot.goes_off.is_none_or(|t| t > now) {
                return now < shot.dies;
            }
            blasts.push((shot.at, who, shot.damage, shot.round.clone(), shot.owner, None, -Vec3::Z));
            return false;
        }
        if let Some(homing) = shot.round.homing {
            super::homing::steer(world, solid, &homing, shot);
        }
        if let Some(every) = shot.round.pursues {
            super::homing::pursue(world, every, shot);
        }
        let falls = shot.round.gravity * pull * dt;
        let step = (shot.velocity - Vec3::Z * falls * 0.5) * dt;
        shot.velocity.z -= falls;
        let length = step.length();
        let direction = step.normalize_or_zero();
        let (mut reach, mut who) = trace(world, solid, shot.at, direction, length.max(1.), shot.owner);
        // `trace` finds characters and things that break; the player is neither.
        if let Some(t) = reaches_player(world, shot.owner, shot.at, direction).filter(|t| *t <= length && *t <= reach) {
            (reach, who) = (t, Some(world.player));
        }
        if reach < length || who.is_some() {
            // The face it hit, for the explosion's and the mark's orientation.
            let wall = if who.is_none() { solid.map(|s| s.shot_sweep(shot.at, shot.at + direction * (reach + 2.), Vec3::ZERO)).filter(|t| t.fraction < 1.).map(|t| t.normal) } else { None };
            let bounces = shot.round.bounces == Bounces::Everything || (shot.round.bounces == Bounces::Walls && who.is_none());
            // One that starts in what it touches has no face to give: back the way it came.
            if let Some(face) = wall.or(Some(-direction)).filter(|_| bounces) {
                shot.at += direction * reach + face * 0.03;
                shot.velocity = bounced(shot.velocity, face, shot.round.bounce);
                if !shot.round.bounce_sound.is_empty() {
                    knocks.push((shot.round.bounce_sound.clone(), shot.at));
                }
                // What it fell this frame doesn't count, or no slow frame rate would let it rest.
                if face.z > FLAT && shot.velocity.length() < STILL + falls {
                    shot.velocity = Vec3::ZERO;
                    shot.rests = Some(now);
                }
                if shot.goes_off.is_none_or(|t| t > now) {
                    return now < shot.dies;
                }
            }
            blasts.push((shot.at + direction * if bounces { 0. } else { reach }, who, shot.damage, shot.round.clone(), shot.owner, wall, direction));
            return false;
        }
        shot.at += step;
        if shot.goes_off.is_some_and(|t| t <= now) {
            blasts.push((shot.at, None, shot.damage, shot.round.clone(), shot.owner, None, direction));
            return false;
        }
        now < shot.dies
    });
    world.flying = flying;
    world.events.extend(knocks.into_iter().map(|(sound, at)| Event::Sound(sound, at)));
    for (at, who, damage, round, owner, wall, direction) in blasts {
        let normal = wall.unwrap_or(-direction);
        if let Some(face) = wall.filter(|_| !round.mark.0.is_empty() && round.mark.1 > 0.) {
            super::fx::mark(world, &round.mark.0, round.mark.1, at, face);
        }
        if let Some(target) = who {
            world.hurt_at(target, damage, Some(owner), &round.means, Some(at));
        }
        world.make_noise(at, None);
        if !round.hit_sound.is_empty() {
            world.events.push(Event::Sound(round.hit_sound.clone(), at));
        }
        // What the explosion's definition plays as it starts: its sound and effects.
        if !round.explosion.is_empty() {
            super::fx::burst(world, assets, &round.explosion, at, normal);
        }
        if round.splash > 0. {
            // From just off what it hit, so that wall isn't in the way.
            world.blast(solid, at + normal, Some(owner), who, round.splash, round.radius, &round.means);
        }
    }
    world.do_harms(solid);
}

/// An item on the map.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub enum Pickup {
    Ammo(String, i32),
    Health(f32),
    Armor(f32),
    Weapon(String),
    /// A collectible that counts towards the game's secrets (`g_secretCount`).
    Secret,
}

/// What an item's definition says it gives.
pub fn pickup_of(assets: &mut Assets, path: &str) -> Option<(Pickup, String)> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c == key).and_then(|(_, a)| a.first().cloned());
    let class = server("classname")?.to_ascii_lowercase();
    let amount = server("amount").and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
    let name = server("name").unwrap_or_default();
    let classes = crate::games::active().rules.classes;
    let pickup = match class.as_str() {
        "ammoentity" | "ammo" => Pickup::Ammo(name.to_ascii_lowercase(), amount as i32),
        "health" | "healthitem" => Pickup::Health(amount),
        "armor" | "armorentity" => Pickup::Armor(amount),
        other if classes.armor.contains(&other) => Pickup::Armor(amount),
        "weapon" => Pickup::Weapon(path.to_owned()),
        other if classes.secret_items.contains(&other) => Pickup::Secret,
        _ => return None,
    };
    let sound = found
        .aliases
        .get("snd_pickup")
        .and_then(|l| l.first().cloned())
        .or_else(|| found.server.iter().find(|(c, a)| c == "aliascache" && a.first().is_some_and(|n| n.eq_ignore_ascii_case("snd_pickup"))).and_then(|(_, a)| a.get(1).cloned()))
        .unwrap_or_default();
    Some((pickup, sound.trim_matches('"').to_owned()))
}

/// An item's name and picture, by its model as a map or script names it.
pub fn label_of(assets: &mut Assets, model: &str) -> (String, String) {
    let model = model.replace('\\', "/").to_ascii_lowercase();
    let path = if model.starts_with("models/") { model } else { format!("models/{model}") };
    let Ok(text) = crate::arena::models::expand(assets, &path) else { return Default::default() };
    let found = sections(&text);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(key)).and_then(|(_, a)| a.first()).map(|v| v.trim_matches('"').to_owned()).unwrap_or_default();
    (server("name"), server("iconname").to_ascii_lowercase())
}

/// A wall terminal, `classname Dispenser` in its definition: so much health, armour or ammunition
/// (`dispenser_type ammo`, of the pool its `dispenser_subtype` names), given at a rate while the
/// player uses it. With `dispenser_instant` one press runs it until the player is full or it's
/// empty (inferred from the training's "until your life signs are normal or the energy in the
/// terminal is exhausted"). `dispenser_regenrate` refills it by so much a second.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dispenser {
    pub kind: String,
    pub subtype: String,
    pub left: f32,
    pub most: f32,
    pub rate: f32,
    pub regen: f32,
    pub instant: bool,
    pub sound: String,
    pub running: bool,
    /// Ammunition given but not yet a whole round.
    pub owed: f32,
}

pub fn dispenser_of(assets: &mut Assets, path: &str) -> Option<Dispenser> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = sections(&text);
    let server = |key: &str| found.server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(key)).map(|(_, a)| a.first().cloned().unwrap_or_default());
    if !server("classname")?.eq_ignore_ascii_case("dispenser") {
        return None;
    }
    let number = |key: &str, or: f32| server(key).and_then(|v| v.parse::<f32>().ok()).unwrap_or(or);
    let most = number("dispenser_maxamount", 100.);
    Some(Dispenser {
        kind: server("dispenser_type").unwrap_or_else(|| "health".into()).to_ascii_lowercase(),
        subtype: server("dispenser_subtype").unwrap_or_default().to_ascii_lowercase(),
        left: most,
        most,
        rate: number("dispenser_rate", 20.).max(1.),
        regen: number("dispenser_regenrate", 0.),
        instant: server("dispenser_instant").is_some(),
        sound: server("dispenser_soundname").unwrap_or_default().trim_matches('"').to_owned(),
        ..Dispenser::default()
    })
}

/// The use key on a terminal within reach starts it; it gives while running.
pub fn tick_dispensers(world: &mut World, using: bool, held: bool, dt: f32) {
    let body = world.ents[world.player].origin + Vec3::Z * 40.;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(mut d) = e.dispenser.clone() else { continue };
        if e.removed || e.hidden {
            continue;
        }
        let near = e.origin.distance(body) < 96.;
        if !d.running && d.regen > 0. {
            d.left = (d.left + d.regen * dt).min(d.most);
        }
        let (have, full) = match d.kind.as_str() {
            "armor" => (world.arsenal.armor, 100.),
            "ammo" => (*world.arsenal.ammo.get(&d.subtype).unwrap_or(&0) as f32 + d.owed, MAX_AMMO as f32),
            _ => (world.player_health, 100.),
        };
        if using && near && !d.running && d.left > 0. && have < full {
            d.running = true;
            if !d.sound.is_empty() {
                world.events.push(Event::Sound(super::world::sound_path(&d.sound), e.origin));
            }
        }
        if d.running {
            let give = (d.rate * dt).min(d.left).min(full - have);
            d.left -= give;
            match d.kind.as_str() {
                "armor" => world.arsenal.armor += give,
                "ammo" => {
                    d.owed += give;
                    let whole = d.owed.floor();
                    d.owed -= whole;
                    *world.arsenal.ammo.entry(d.subtype.clone()).or_default() += whole as i32;
                }
                _ => world.player_health += give,
            }
            if d.left <= 0. || have + give >= full || !near || (!d.instant && !held) {
                d.running = false;
            }
        }
        world.ents[id].dispenser = Some(d);
    }
}

/// Walking over something useful picks it up, unless there's no room for it.
pub fn tick_pickups(world: &mut World, assets: &mut Assets) {
    let feet = world.ents[world.player].origin;
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some((pickup, sound)) = e.pickup.clone() else { continue };
        if e.removed || e.hidden || e.origin.distance(feet) > 52. {
            continue;
        }
        let what = pickup.clone();
        let taken = match pickup {
            Pickup::Ammo(name, amount) => {
                let pool = world.arsenal.ammo.entry(name).or_default();
                let room = *pool < MAX_AMMO;
                *pool = (*pool + amount).min(MAX_AMMO);
                room
            }
            Pickup::Health(amount) => {
                let room = world.player_health < 100.;
                if room {
                    world.player_health = (world.player_health + amount).min(100.);
                }
                room
            }
            Pickup::Armor(amount) => {
                let room = world.arsenal.armor < 100.;
                if room {
                    world.arsenal.armor = (world.arsenal.armor + amount).min(100.);
                }
                room
            }
            Pickup::Weapon(path) => {
                give_weapon(world, assets, &path);
                true
            }
            Pickup::Secret => {
                let at = world.ents[id].origin;
                let key = format!("{} {:.0} {:.0} {:.0}", world.map_name, at.x, at.y, at.z);
                world.secrets.insert(key);
                true
            }
        };
        if taken {
            super::notices::taken(world, assets, id, &what);
            world.ents[id].removed = true;
            if !sound.is_empty() {
                world.events.push(Event::Sound(super::world::sound_path(&sound), feet));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_heals_until_full() {
        let mut w = World::default();
        w.player = w.ents.len();
        w.ents.push(Ent::default());
        w.player_health = 90.;
        w.ents.push(Ent { origin: vec3(40., 0., 40.), dispenser: Some(Dispenser { kind: "health".into(), left: 200., most: 200., rate: 40., instant: true, ..Dispenser::default() }), ..Default::default() });
        tick_dispensers(&mut w, true, false, 0.1);
        for _ in 0..10 {
            tick_dispensers(&mut w, false, false, 0.1);
        }
        assert_eq!(w.player_health, 100.);
        let d = w.ents[1].dispenser.as_ref().unwrap();
        assert!(!d.running && (d.left - 190.).abs() < 1e-3);
    }

    #[test]
    fn a_dry_weapon_gives_way_to_the_next_that_can_fire() {
        let gun = |name: &str, regen: f32| {
            let mut w = PlayerWeapon { name: name.into(), ..Default::default() };
            w.modes[0] = Mode { ammo: name.into(), required: 5, regen, ..Default::default() };
            Rc::new(w)
        };
        let mut a = Arsenal { weapons: vec![gun("phaser", 3.), gun("shotgun", 0.), gun("empty", 0.), gun("rifle", 0.)], current: Some(1), ..Default::default() };
        a.ammo = [("phaser", 50), ("shotgun", 5), ("empty", 4), ("rifle", 5)].into_iter().map(|(n, c)| (n.to_string(), c)).collect();
        assert_eq!(a.spare(), None, "one shot left");
        a.ammo.insert("shotgun".into(), 4);
        assert_eq!(a.spare(), Some(3), "past the empty one");
        a.ammo.insert("rifle".into(), 0);
        assert_eq!(a.spare(), Some(0), "the phaser last");
        a.current = Some(0);
        a.ammo.insert("phaser".into(), 0);
        assert_eq!(a.spare(), None, "it refills itself");
        // A tool is never spent, but there is a gun to draw instead of it.
        a.weapons.push(Rc::new(PlayerWeapon { name: "tricorder".into(), tool: true, ..Default::default() }));
        a.current = Some(4);
        a.ammo.insert("rifle".into(), 5);
        assert_eq!((a.spare(), a.next_gun()), (None, Some(3)));
        // Against a foe too close for a burst, only a gun whose shots don't will do.
        let grenades = PlayerWeapon { name: "grenades".into(), modes: [Mode { ammo: "grenades".into(), required: 5, burst: 200., ..Default::default() }, Mode::default(), Mode::default()], ..Default::default() };
        a.weapons.insert(2, Rc::new(grenades));
        a.ammo.insert("grenades".into(), 5);
        a.current = Some(1);
        assert_eq!((a.next_gun(), a.next_direct(), a.spare()), (Some(2), Some(4), Some(4)), "the rifle before the grenades");
        a.ammo.insert("rifle".into(), 0);
        a.weapons.remove(0);
        a.current = Some(0);
        assert_eq!((a.next_direct(), a.spare()), (None, Some(1)), "grenades when there is nothing else");
    }

    #[test]
    fn energy_terminal_gives_its_ammunition() {
        let mut w = World::default();
        w.player = w.ents.len();
        w.ents.push(Ent::default());
        w.player_health = 50.;
        w.arsenal.ammo.insert("plasma".into(), MAX_AMMO - 30);
        let terminal = Dispenser { kind: "ammo".into(), subtype: "plasma".into(), left: 200., most: 200., rate: 40., instant: true, ..Dispenser::default() };
        w.ents.push(Ent { origin: vec3(40., 0., 40.), dispenser: Some(terminal), ..Default::default() });
        tick_dispensers(&mut w, true, false, 0.1);
        for _ in 0..20 {
            tick_dispensers(&mut w, false, false, 0.1);
        }
        assert_eq!(w.arsenal.ammo["plasma"], MAX_AMMO);
        assert_eq!(w.player_health, 50., "an energy terminal doesn't heal");
        assert!(!w.ents[1].dispenser.as_ref().unwrap().running);
    }

    fn round(extra: Round) -> World {
        let mut w = World::default();
        w.rounds.insert("models/shot.tik".into(), Some(Round { speed: 1000., ..extra }));
        w.ents.push(Ent::default());
        w
    }

    #[test]
    fn a_charge_sets_the_speed_of_a_shot() {
        let r = Round { speed: 3000., uncharged: Some(1400.), lift: vec3(0., 0., 175.), ..Default::default() };
        assert_eq!(parting(&r, Vec3::X, None, 0., Vec3::ZERO), vec3(1400., 0., 175.));
        assert_eq!(parting(&r, Vec3::X, None, 0.5, Vec3::ZERO).x, 2200.);
        assert_eq!(parting(&r, Vec3::X, None, 1., vec3(100., 50., 0.)).x, 3100., "with the shooter's own speed");
        assert_eq!(parting(&r, Vec3::X, None, 1., vec3(-100., 0., 0.)).x, 3000., "but not backwards");
        let plain = Round { speed: 700., own_speed: true, ..Default::default() };
        assert_eq!(parting(&plain, Vec3::Y, None, 0., vec3(0., 90., 0.)).y, 700.);
    }

    #[test]
    fn a_charge_picks_the_projectile() {
        let mode = Mode { projectile_path: "models/bolt_scaled.tik".into(), charged_models: 4, ..Default::default() };
        assert_eq!([0., 0.3, 0.99, 1.].map(|c| mode.projectile(c)), ["1", "2", "4", "4"].map(|n| format!("models/bolt_scaled{n}.tik")));
        assert_eq!(Mode { charged_models: 0, ..mode }.projectile(1.), "models/bolt_scaled.tik");
    }

    #[test]
    fn a_grenade_bounces_comes_to_rest_and_goes_off_in_its_time() {
        let floor = Solid::fixture(&[(vec3(-500., -500., -20.), vec3(500., 500., 0.)), (vec3(300., -500., 0.), vec3(320., 500., 400.))]);
        let on_ground = Some(("models/lying.tik".to_owned(), 70., 200.));
        let mut w = round(Round { gravity: 1.75, bounces: Bounces::Walls, bounce: 0.7, life: Some(6.), triggered: true, settles: 0.15, on_ground, ..Default::default() });
        let mut assets = Assets::fixture();
        let run = |w: &mut World, assets: &mut Assets, seconds: f32| {
            for _ in 0..(seconds * 60.) as u32 {
                w.time += 1. / 60.;
                tick_flying(w, assets, Some(&floor), 1. / 60.);
            }
        };
        let player = w.player;
        launch(&mut w, &mut assets, "models/shot.tik", vec3(0., 0., 60.), Vec3::X, player);
        run(&mut w, &mut assets, 0.4);
        assert!(w.flying[0].velocity.x < 0. && w.flying[0].at.x < 300., "back off the wall");
        run(&mut w, &mut assets, 4.);
        let lying = &w.flying[0];
        assert!(lying.rests.is_some() && lying.at.z.abs() < 2., "at rest at {}", lying.at);
        assert_eq!((lying.round.splash, lying.round.radius), (70., 200.), "goes off as one on the ground");
        run(&mut w, &mut assets, 2.);
        assert!(w.flying.is_empty(), "its time is up");
    }

    #[test]
    fn the_second_fire_sets_off_what_is_out() {
        let mut w = round(Round { triggered: true, life: Some(9.), ..Default::default() });
        let mut assets = Assets::fixture();
        let modes = [Mode::default(), Mode { trigger: true, ..Default::default() }, Mode::default()];
        w.arsenal.weapons = vec![Rc::new(PlayerWeapon { name: "launcher".into(), modes, ..Default::default() })];
        w.arsenal.current = Some(0);
        let player = w.player;
        launch(&mut w, &mut assets, "models/shot.tik", Vec3::ZERO, Vec3::X, player);
        launch(&mut w, &mut assets, "models/shot.tik", vec3(0., 500., 0.), Vec3::X, player + 7);
        shoot(&mut w, &mut assets, None, Some("MODE2"));
        w.time += 0.1;
        tick_flying(&mut w, &mut assets, None, 0.1);
        assert_eq!(w.flying.iter().map(|s| s.owner).collect::<Vec<_>>(), [player + 7], "only the player's");
    }

    #[test]
    fn a_swing_reaches_as_far_as_its_own_size() {
        let body = (vec3(112., -16., 0.), vec3(144., 16., 92.));
        let from = vec3(0., 0., 60.);
        // The bat'leth, 20 wide and 96 long, against someone 128 away: its width just takes them in.
        assert!(swing_meets(from, Vec3::X, 96., 20., 45., body).is_some());
        assert!(swing_meets(from, Vec3::X, 96., 0., 0., body).is_none());
        assert!(swing_meets(from, -Vec3::X, 96., 20., 45., body).is_none(), "not behind");
        // A stamp, all round and with no length.
        assert!(swing_meets(from, -Vec3::X, 0., 192., 64., body).is_some());
    }

    #[test]
    fn a_locked_choice_keeps_the_weapon_that_is_out() {
        let mut a = Arsenal { weapons: vec![Rc::new(PlayerWeapon { name: "phaser".into(), ..Default::default() }), Rc::new(PlayerWeapon { name: "batleth".into(), ..Default::default() })], ..Default::default() };
        // As m9l1a starts: put away, then locked, and handing out weapons brings none out.
        a.holstered = true;
        a.locked = true;
        a.select("phaser");
        a.cycle(1);
        a.toggle_holster();
        assert!(a.holstered && a.current.is_none());
        // Its duel: unlocked for the bat'leth, then locked with it out.
        a.locked = false;
        a.select("batleth");
        a.locked = true;
        a.select("phaser");
        a.cycle(1);
        a.toggle_holster();
        assert!(!a.holstered && a.weapon().is_some_and(|w| w.name == "batleth"));
    }

    #[test]
    fn a_secret_item_is_counted_once_by_where_it_was() {
        let mut w = World::default();
        w.map_name = "m1".into();
        w.player = w.ents.len();
        w.ents.push(Ent::default());
        w.ents.push(Ent { origin: vec3(10., 0., 0.), pickup: Some((Pickup::Secret, String::new())), ..Default::default() });
        let mut assets = Assets::fixture();
        tick_pickups(&mut w, &mut assets);
        assert!(w.ents[1].removed);
        assert_eq!(w.secrets.iter().collect::<Vec<_>>(), ["m1 10 0 0"]);
    }

    fn rifle() -> Rc<PlayerWeapon> {
        Rc::new(PlayerWeapon {
            name: "rifle".into(),
            modes: [
                Mode { bullet: true, ammo: "fed".into(), required: 5, clip: 20, start: 50, damage: 10., range: 1000., ..Mode::default() },
                Mode::default(),
                Mode::default(),
            ],
            ..PlayerWeapon::default()
        })
    }

    #[test]
    fn the_tricorder_steps_through_the_view_modes_it_has_and_was_given() {
        let mut w = World::default();
        let tricorder = PlayerWeapon { name: "tricorder".into(), view_modes: vec!["normal".into(), "structuralintegrity".into(), "tripwire".into(), "tracegas".into()], ..PlayerWeapon::default() };
        w.arsenal.give(Rc::new(tricorder));
        w.arsenal.select("tricorder");
        w.view_modes = vec!["none".into(), "tracegas".into(), "structuralintegrity".into()];
        change_view_mode(&mut w);
        assert_eq!(w.view_mode, "structuralintegrity");
        change_view_mode(&mut w);
        assert_eq!(w.view_mode, "tracegas", "tripwire wasn't given");
        change_view_mode(&mut w);
        assert_eq!(w.view_mode, "");
    }

    #[test]
    fn a_puzzle_finds_its_item_by_kind_and_prefers_the_one_in_hand() {
        let mut a = Arsenal::default();
        a.give(rifle());
        let kind = |name: &str| Rc::new(PlayerWeapon { name: name.into(), type_name: "tricorder".into(), ..PlayerWeapon::default() });
        a.give(kind("tricorder"));
        a.give(kind("tricorder-stx"));
        assert_eq!(a.item_slot("Tricorder"), Some(1), "the first by its name or kind");
        a.select("tricorder-stx");
        assert_eq!(a.item_slot(" tricorder "), Some(2), "the one in hand is that kind too");
        assert_eq!(a.item_slot("Datapad"), None);
    }

    #[test]
    fn a_new_weapon_loads_its_clip_from_its_starting_ammo() {
        let mut a = Arsenal::default();
        assert!(a.give(rifle()));
        a.select("Rifle");
        assert_eq!(a.loaded(), 20);
        assert_eq!(a.ammo["fed"], 30);
        assert!(!a.give(rifle()), "a second one only adds ammunition");
        assert_eq!(a.ammo["fed"], 80);
    }

    #[test]
    fn a_shot_sends_its_bullets_and_each_strays_by_its_spread_over_its_range() {
        for _ in 0..200 {
            let end = stray(Vec3::X, vec2(130., 0.), 1250.);
            assert!((end.y / end.x).abs() <= 0.1041 && end.z == 0.);
        }
        assert_eq!(stray(Vec3::X, Vec2::ZERO, 1000.), Vec3::X);
        let mut w = World::default();
        w.player = w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        w.arsenal.eye = vec3(0., 0., 32.);
        w.arsenal.forward = Vec3::X;
        let mut gun = Rc::into_inner(rifle()).unwrap();
        gun.modes[0].bullets = 9;
        w.arsenal.give(Rc::new(gun));
        w.arsenal.select("rifle");
        let mut assets = Assets::fixture();
        let rig = Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
        let foe = w.add_named(Ent { name: "foe".into(), class: "actor".into(), solid: true, origin: vec3(100., 0., 0.), ..Default::default() });
        super::super::acting::give_body(&mut w, &mut assets, foe, rig, 1., None);
        shoot(&mut w, &mut assets, None, None);
        assert_eq!(w.ents[foe].actor.as_ref().unwrap().health, 10., "nine of ten");
        assert_eq!(w.arsenal.hits, 1);
    }

    #[test]
    fn a_broken_weapon_fires_nothing_until_it_is_mended() {
        let mut w = World::default();
        w.world_object = w.add_named(Ent { name: "world".into(), class: "worldspawn".into(), ..Default::default() });
        w.player = w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        w.arsenal.give(rifle());
        w.arsenal.select("rifle");
        let mut assets = Assets::fixture();
        let on = w.world_object;
        let mut tell = |w: &mut World, name: &str| {
            use super::super::vm::Host;
            Binding { world: w, assets: &mut assets }.command(None, Some(on), name, &[Value::Str("Rifle".into())]);
            pull_trigger(w, &mut assets, None, 0);
            w.time += 5.;
        };
        tell(&mut w, "addbroken");
        assert_eq!((w.arsenal.shots, w.arsenal.loaded()), (0, 20));
        tell(&mut w, "removebroken");
        assert_eq!((w.arsenal.shots, w.arsenal.loaded()), (1, 15));
    }

    #[test]
    fn firing_empties_the_clip_and_reloading_draws_on_the_pool() {
        let mut a = Arsenal::default();
        a.give(rifle());
        a.select("rifle");
        let mode = a.weapon().unwrap().modes[0].clone();
        for _ in 0..4 {
            assert!(a.can_pay(&mode));
            a.pay(&mode);
        }
        assert_eq!(a.loaded(), 0);
        assert!(!a.can_pay(&mode));
        assert!(a.reload());
        assert_eq!(a.loaded(), 20);
        assert_eq!(a.ammo["fed"], 10);
        assert!(!a.reload(), "already full");
    }

    #[test]
    fn armor_takes_harm_first() {
        let mut a = Arsenal { armor: 30., ..Arsenal::default() };
        assert_eq!(a.absorb(20.), 0.);
        assert_eq!(a.armor, 10.);
        assert_eq!(a.absorb(20.), 10.);
        assert_eq!(a.armor, 0.);
    }

    #[test]
    fn a_ray_finds_a_box_only_if_it_goes_through() {
        let (lo, hi) = (vec3(10., -1., -1.), vec3(12., 1., 1.));
        assert_eq!(ray_box(Vec3::ZERO, Vec3::X, lo, hi), Some(10.));
        assert_eq!(ray_box(Vec3::ZERO, Vec3::Y, lo, hi), None);
        assert_eq!(ray_box(Vec3::X * 20., Vec3::X, lo, hi), None, "behind it");
    }

    #[test]
    fn a_shot_hits_who_it_points_at_and_stops_at_walls() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let rig = Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)]));
        let mut assets = Assets::fixture();
        let who = world.add_named(Ent { origin: vec3(200., 0., 0.), solid: true, ..Default::default() });
        super::super::acting::give_body(&mut world, &mut assets, who, rig, 1., None);
        let eye = vec3(0., 0., 40.);
        assert_eq!(trace(&world, None, eye, Vec3::X, 1000., 0).1, Some(who));
        assert_eq!(trace(&world, None, eye, Vec3::Y, 1000., 0).1, None);
        world.ents[who].solid = false;
        assert_eq!(trace(&world, None, eye, Vec3::X, 1000., 0).1, None, "`notsolid`, alive or not, lets shots by");
        assert!(struck(&world, None, eye, Vec3::X, 1000., 8., 8., 0).is_empty(), "and swings");
        world.ents[who].solid = true;
        assert_eq!(struck(&world, None, eye, Vec3::X, 1000., 8., 8., 0).len(), 1);
        let wall = Solid::fixture(&[(vec3(100., -500., -500.), vec3(110., 500., 500.))]);
        let (reach, hit) = trace(&world, Some(&wall), eye, Vec3::X, 1000., 0);
        assert_eq!(hit, None);
        assert!(reach < 101., "{reach}");
    }
    #[test]
    fn a_hidden_thing_is_still_shot_while_it_is_solid() {
        let mut world = World::default();
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let weld = Ent { name: "weld".into(), origin: vec3(200., 0., 40.), solid: true, hidden: true, on_damage: "welded".into(), ..Default::default() };
        let weld = world.add_named(weld);
        let shot = |world: &World| trace(world, None, vec3(0., 0., 40.), Vec3::X, 1000., 0).1;
        assert_eq!(shot(&world), Some(weld));
        world.ents[weld].solid = false;
        assert_eq!(shot(&world), None, "`notsolid` takes it out of the way");
        world.ents[weld].solid = true;
        world.ents[weld].on_damage.clear();
        assert_eq!(shot(&world), None, "nothing to be harmed");
    }
}
