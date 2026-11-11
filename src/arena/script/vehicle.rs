//! A thing the player gets into and works from where it stands: `$player.useentity($turret)`.
//! Its model definition says what it is (`classname StationaryVehicle`), how far the view may
//! turn from where it faces (`restrictrotation`, `restrictpitch`, in degrees either side) and the
//! weapon it fires (`setweapon`). While in it the player stands at its origin, looking out from
//! it, and doesn't walk; the vehicle's model turns with the view; with `disableinventory` the
//! player can't change weapon. `lock` on it keeps the player in, and Use gets out when it is
//! unlocked.

/// The vehicle the player is in.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vehicle {
    /// The entity, by its place in the entity list.
    pub ent: usize,
    /// Where it faces, in degrees, as the map's `angle`.
    pub yaw: f32,
    /// How far the view may turn from `yaw`, and up or down, in degrees; none is any way.
    pub yaw_limit: Option<f32>,
    pub pitch_limit: Option<f32>,
    /// The weapon the player works it with, as the model definition names it.
    pub weapon: String,
    /// Kept in by the script (`lock`).
    pub locked: bool,
    /// The weapon the player held before getting in, to hold again on getting out.
    pub held_before: Option<String>,
    /// The vehicle's weapon as the player carries it, taken away on getting out.
    #[serde(default)]
    pub given: Option<String>,
    /// The player can't change weapon while in it (`disableinventory`).
    #[serde(default)]
    pub no_inventory: bool,
}

impl Vehicle {
    /// Reads a model definition's server commands. Only stationary vehicles are worked from;
    /// anything else isn't a vehicle.
    pub fn from_tiki(ent: usize, yaw: f32, server: &[(String, Vec<String>)]) -> Option<Self> {
        let get = |name: &str| server.iter().rev().find(|(c, _)| c.eq_ignore_ascii_case(name)).map(|(_, a)| a.clone());
        let class = get("classname")?.first()?.to_ascii_lowercase();
        if class != "stationaryvehicle" {
            return None;
        }
        let number = |name: &str| get(name).and_then(|a| a.first()?.parse::<f32>().ok()).filter(|v| v.is_finite() && *v > 0.);
        let weapon = get("setweapon").and_then(|a| a.first().cloned()).unwrap_or_default().trim_matches('"').to_owned();
        Some(Self {
            ent,
            yaw,
            yaw_limit: number("restrictrotation"),
            pitch_limit: number("restrictpitch"),
            weapon,
            locked: false,
            held_before: None,
            given: None,
            no_inventory: get("disableinventory").is_some(),
        })
    }

    /// How the vehicle's model is turned to follow a view of this yaw and pitch (radians, pitch
    /// up positive), as the player's own weapon is.
    pub fn turned(yaw: f32, pitch: f32) -> macroquad::math::Quat {
        macroquad::math::Quat::from_rotation_z(yaw) * macroquad::math::Quat::from_rotation_y(-pitch)
    }

    /// The view turned only as far as the vehicle lets it: yaw and pitch in radians.
    pub fn clamp_view(&self, yaw: f32, pitch: f32) -> (f32, f32) {
        let yaw = match self.yaw_limit {
            Some(limit) => {
                let base = self.yaw.to_radians();
                let off = (yaw - base + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                base + off.clamp(-limit.to_radians(), limit.to_radians())
            }
            None => yaw,
        };
        let pitch = match self.pitch_limit {
            Some(limit) => pitch.clamp(-limit.to_radians(), limit.to_radians()),
            None => pitch,
        };
        (yaw, pitch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turret() -> Vec<(String, Vec<String>)> {
        [
            ("classname", vec!["StationaryVehicle"]),
            ("restrictpitch", vec!["30"]),
            ("restrictrotation", vec!["90"]),
            ("setweapon", vec!["\"models/weapons/worldmodel-enterprise.tik\""]),
            ("disableinventory", vec![]),
        ]
        .into_iter()
        .map(|(c, a)| (c.to_owned(), a.into_iter().map(str::to_owned).collect()))
        .collect()
    }

    #[test]
    fn a_stationary_vehicle_reads_its_limits_and_weapon() {
        let v = Vehicle::from_tiki(7, 180., &turret()).unwrap();
        assert_eq!((v.ent, v.yaw_limit, v.pitch_limit), (7, Some(90.), Some(30.)));
        assert_eq!(v.weapon, "models/weapons/worldmodel-enterprise.tik");
        assert!(v.no_inventory, "disableinventory keeps the player to its weapon");
        let not = vec![("classname".to_owned(), vec!["ScriptModel".to_owned()])];
        assert!(Vehicle::from_tiki(7, 0., &not).is_none());
    }

    #[test]
    fn the_view_turns_only_as_far_as_the_vehicle_lets_it() {
        let v = Vehicle::from_tiki(0, 180., &turret()).unwrap();
        let (yaw, pitch) = v.clamp_view(0., 1.2);
        // Facing 0 is 180 degrees off a turret facing 180; it stops 90 degrees round.
        assert!((yaw.to_degrees().rem_euclid(360.) - 90.).abs() < 0.01 || (yaw.to_degrees().rem_euclid(360.) - 270.).abs() < 0.01);
        assert!((pitch - 30f32.to_radians()).abs() < 1e-5);
        let (yaw, _) = v.clamp_view(std::f32::consts::PI + 0.5, 0.);
        assert!((yaw - (std::f32::consts::PI + 0.5)).abs() < 1e-5, "within the limit it is left alone");
    }

    #[test]
    fn the_model_turns_to_where_the_view_looks() {
        let forward = |yaw: f32, pitch: f32| Vehicle::turned(yaw, pitch) * macroquad::math::Vec3::X;
        assert!((forward(std::f32::consts::FRAC_PI_2, 0.) - macroquad::math::Vec3::Y).length() < 1e-5);
        assert!(forward(0., 0.4).z > 0.3, "looking up raises its front");
    }
}
