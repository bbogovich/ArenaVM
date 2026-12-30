//! The place for a game whose weapons, items and display are not described by definitions the
//! shared code reads: such a game gives functions of its own (`Rules::arms`), and the shared code
//! calls them where it would do the work itself. What they build on is shared: the weapons carried
//! and the ammunition pools (`arsenal::Arsenal`), shots, projectiles and blasts (`arsenal::shoot`,
//! `launch`, `World::blast`) and harm (`World::hurt_at`).
use super::arsenal::PlayerWeapon;
use super::world::World;
use crate::assets::Assets;
use crate::collision::World as Solid;
use crate::parts::Assembly;
use macroquad::prelude::{Color, Vec3};
use std::any::Any;
use std::rc::Rc;

/// What a game does with weapons, items and its display.
#[derive(Debug)]
pub struct Arms {
    /// The commands that fire each way while held.
    pub trigger: [&'static str; 2],
    /// Commands of its own, each passed to `command` when pressed.
    pub commands: &'static [&'static str],
    /// A weapon by the path `PlayerWeapon::path` gave it, for one carried into a level or a save.
    pub weapon: fn(&mut Assets, &str) -> Option<PlayerWeapon>,
    /// A level has been loaded and the player stands in it: what they carry if they bring nothing.
    pub start: fn(&mut World, &mut Assets, &Solid),
    /// The trigger is held on one way of firing.
    pub fire: fn(&mut World, &mut Assets, Option<&Solid>, usize),
    /// Each frame that isn't paused, before the trigger is looked at.
    pub tick: fn(&mut World, &mut Assets, &Moment),
    pub command: fn(&mut World, &str),
    /// An entity is set off. True when that is all there is to it, and its targets aren't fired.
    pub fired: fn(&mut World, usize) -> bool,
    /// What an entity still has to give a player who uses or touches it, for drives.
    pub refill: fn(&World, usize) -> Option<Refill>,
    /// What is drawn in the hand for the weapon held, asked when that changes, and how it is held
    /// at each moment. The parts stay the same in number and order.
    pub hand: fn(&World, &mut Assets) -> Option<Assembly>,
    pub hold: fn(&World, &mut Assembly),
    /// The display over the view, back to front.
    pub display: fn(&World) -> Vec<Picture>,
}

/// What a station that restores something has for the player as they are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Refill {
    /// The player is badly off for it: worth a few steps out of the way.
    pub short: bool,
    /// It has some left and the player isn't full.
    pub more: bool,
    /// It has been started, and gives of itself.
    pub running: bool,
    /// It gives by touch, not by use.
    pub by_touch: bool,
}

/// What the game loop knows of the player this frame.
pub struct Moment {
    pub feet: Vec3,
    /// Use was pressed this frame.
    pub using: bool,
    pub dt: f32,
}

/// A picture on the display, or a filled box where it names no image. Places and sizes are on a
/// page 640 across and 480 down.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub image: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub colour: Color,
}

/// What such a game keeps from frame to frame. None of it is saved: it is made again or over in
/// moments. What lasts goes in entities' variables, the pools and `World::game_vars`.
#[derive(Default)]
pub struct Stock {
    /// Its tables, as it read them.
    pub tables: Option<Rc<dyn Any>>,
    /// The way of firing whose trigger is held, and whether it was pulled since the last tick.
    pub pulled: Option<usize>,
    pub pulled_now: bool,
    /// The way of firing of the last shot, and when it was.
    pub shot: Option<(usize, f32)>,
    /// The weapon out at the last tick, and when it came out.
    pub out: Option<String>,
    pub out_at: f32,
    /// Health and ammunition at the last tick, and when each last changed.
    pub health: (f32, f32),
    pub ammo: (i32, f32),
    /// What has built up towards the next unit of something that refills.
    pub refill: f32,
    pub zoom: Zoom,
}

/// A zoom the game works itself, from the `+zoom` command: what it sets the view to is
/// `Arsenal::sight`.
#[derive(Default)]
pub struct Zoom {
    /// `+zoom` is down now, as the game loop saw it, and was at the last tick.
    pub held: bool,
    pub was_held: bool,
    pub stage: ZoomStage,
    /// When the stage began, and when its sound last played.
    pub since: f32,
    pub sounded: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ZoomStage {
    #[default]
    Out,
    Closing,
    Held,
}
