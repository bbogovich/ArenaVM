//! Elite Force's display: health and armour in the lower left corner, the ammunition of the weapon
//! held in the lower right, and the weapons carried for a moment after a change. The pictures are
//! the game's; where each goes and its colours are the program's figures.
use super::weapons::{held, most, tables};
use crate::arena::script::arms::Picture;
use crate::arena::script::world::World;
use macroquad::prelude::Color;

const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.)
}
const YELLOW: Color = rgb(1., 1., 0.);
const PALE: Color = rgb(0.75, 0.75, 0.75);
const RED: Color = rgb(1., 0., 0.);
const DARK_RED: Color = rgb(0.7, 0., 0.);
/// Each part's lit colour and its dark one.
const HEALTH: [Color; 2] = [rgb(0.8, 0.4, 0.2), rgb(0.56, 0.21, 0.03)];
const ARMOUR: [Color; 2] = [rgb(0.65, 0.56, 0.78), rgb(0.44, 0.34, 0.6)];
/// By the kind of ammunition: Starfleet's, the crystals' and the phaser's.
const AMMO: [[Color; 2]; 3] = [[rgb(0.3, 0.63, 0.82), rgb(0.19, 0.29, 0.46)], [rgb(0.82, 0.53, 0.71), rgb(0.57, 0.27, 0.46)], [rgb(1., 0.8, 0.4), rgb(0.61, 0.44, 0.11)]];
/// How long a rise in health and a change in ammunition light their figures, and how long the
/// weapons carried are shown after a change (the last assumed).
const HEALTH_LIT: f32 = 0.1;
const AMMO_LIT: f32 = 0.2;
const CHOICE: f32 = 1.4;

pub const DIGITS: [&str; 10] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];

fn piece(image: &str, x: f32, y: f32, w: f32, h: f32, colour: Color) -> Picture {
    let image = if image.is_empty() { String::new() } else { format!("gfx/interface/{image}") };
    Picture { image, x, y, w, h, colour }
}

/// A figure of up to three digits, against the right of the room for three. `small` digits are half
/// the height.
fn figure(out: &mut Vec<Picture>, value: i32, x: f32, y: f32, small: bool, colour: Color) {
    let text = value.clamp(-99, 999).to_string();
    let (h, step) = if small { (16., 6.) } else { (32., 11.) };
    let mut at = x + 2. + (3 - text.len()) as f32 * step;
    for c in text.chars() {
        let name = c.to_digit(10).map_or("minus", |d| DIGITS[d as usize]);
        let image = format!("gfx/2d/numbers/{}{name}", if small { "t_" } else { "" });
        out.push(Picture { image, x: at, y, w: 16., h, colour });
        at += step;
    }
}

/// A bar from `x`, `length` long when full: the lit part and the rest.
fn bar(out: &mut Vec<Picture>, (x, y, length, h): (f32, f32, f32, f32), part: f32, lit: Color, dark: Color) {
    let w = (part.clamp(0., 1.) * length).round();
    // Only its own empty part is left out: the scope's mirrored pictures have a negative width.
    out.extend([piece("", x, y, w, h, lit), piece("", x + w, y, length - w, h, dark)].into_iter().filter(|p| p.w > 0.));
}

pub fn pictures(world: &World) -> Vec<Picture> {
    let mut out = Vec::new();
    // The scope lies under the figures.
    super::zoom::pictures(world, &mut out);
    let now = world.time;
    let health = world.player_health.max(0.);
    // A bar is full at the player's limit (assumed of the game's display); low is a quarter of the
    // usual one.
    let full = super::skill::max_health(world);
    let low = health < super::skill::HEALTH / 4.;
    let [lit, dark] = if low { [RED, DARK_RED] } else { HEALTH };
    // Low, the figure and the bar flash (how fast is assumed).
    let lit = if low && (now * 4.) as i32 % 2 == 1 { dark } else { lit };
    out.push(piece("healthcap1", 5., 429., 32., 64., dark));
    out.push(piece("ammobar", 64., 429., 6., 25., dark));
    bar(&mut out, (72., 429., 73., 25.), health / full, lit, dark);
    out.push(piece("healthcap2", 147., 429., 16., 32., dark));
    let raised = world.arms.health.1 > 0. && now - world.arms.health.1 < HEALTH_LIT;
    figure(&mut out, health.ceil() as i32, 23., 425., false, if raised { PALE } else { lit });

    let armour = world.arsenal.armor.max(0.);
    out.push(piece("armorcap1", 20., 458., 32., 16., ARMOUR[1]));
    out.push(piece("ammobar", 64., 458., 6., 12., ARMOUR[1]));
    bar(&mut out, (72., 458., 73., 12.), armour / full, ARMOUR[0], ARMOUR[1]);
    out.push(piece("armorcap2", 147., 458., 16., 16., ARMOUR[1]));
    figure(&mut out, armour.ceil() as i32, 44., 458., true, ARMOUR[0]);

    let Some(tables) = tables(world) else { return out };
    let def_of = |name: &str| tables.weapons.iter().find(|d| d.name == name);
    let Some(weapon) = world.arsenal.weapon() else { return out };
    if let Some(def) = def_of(&weapon.name).filter(|d| d.ammo > 0 && !weapon.tool) {
        let (have, [lit, dark]) = (held(world, def.ammo), AMMO[def.ammo - 1]);
        out.push(piece("ammouppercap1", 613., 429., 32., 64., dark));
        out.push(piece("ammouppercap2", 572., 429., 16., 32., dark));
        out.push(piece("ammolowercap1", 613., 458., 16., 16., dark));
        bar(&mut out, (578., 458., 33., 12.), have as f32 / most(world, &tables, def.ammo).max(1) as f32, lit, ARMOUR[1]);
        out.push(piece("ammolowercap2", 572., 458., 16., 16., dark));
        let changed = world.arms.ammo.1 > 0. && now - world.arms.ammo.1 < AMMO_LIT;
        figure(&mut out, have, 573., 425., false, if changed { YELLOW } else { lit });
    }
    // The weapons carried, the one out framed. Where they go is assumed.
    if world.arms.out_at > 0. && now - world.arms.out_at < CHOICE {
        let icons: Vec<_> = world.arsenal.weapons.iter().filter_map(|w| Some((w.name == weapon.name, def_of(&w.name)?.icon.clone()))).filter(|(_, icon)| !icon.is_empty()).collect();
        let mut x = 320. - icons.len() as f32 * 20.;
        for (out_now, image) in icons {
            if out_now {
                out.push(piece("", x + 1., 383., 38., 38., HEALTH[0]));
            }
            let colour = if out_now { rgb(1., 1., 1.) } else { PALE };
            out.push(Picture { image, x: x + 4., y: 386., w: 32., h: 32., colour });
            x += 40.;
        }
    }
    out
}
