//! Armature cinematics: a `.cin` names actors, the long clips they play, and the cuts between
//! cameras, whose paths are in `.kfc` files with one sample per frame.
use macroquad::prelude::*;

#[derive(Clone, Debug, Default)]
pub struct CinActor {
    pub name: String,
    pub tiki: String,
    pub anim: String,
    pub origin: Vec3,
    pub yaw: f32,
    pub remove_after: bool,
    pub always_spawn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Cut {
    pub camera: String,
    pub frame: u32,
    pub fade_out: f32,
    pub fade_in: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Cin {
    pub origins: Vec<(String, Vec3, f32)>,
    pub actors: Vec<CinActor>,
    /// Camera name to the file holding its path.
    pub cameras: Vec<(String, String)>,
    pub cuts: Vec<Cut>,
}

pub fn parse(text: &str) -> Cin {
    let mut cin = Cin::default();
    let mut block = String::new();
    let mut names: Vec<(String, Vec3, f32)> = Vec::new();
    let mut actor = CinActor::default();
    let mut origin = (String::new(), Vec3::ZERO, 0.);
    let mut camera = (String::new(), String::new());
    let mut cut = Cut::default();
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("");
        let Ok(words) = crate::bsp::tokens(line) else { continue };
        let Some(first) = words.first() else { continue };
        let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
        let value = || words.get(1).cloned().unwrap_or_default();
        match first.to_ascii_lowercase().as_str() {
            "origin" if words.len() == 1 => {
                block = "origin".into();
                origin = (String::new(), Vec3::ZERO, 0.);
            }
            "actor" if words.len() == 1 => {
                block = "actor".into();
                actor = CinActor::default();
            }
            "camera" if words.len() == 1 => {
                block = "camera".into();
                camera = (String::new(), String::new());
            }
            "cut" if words.len() == 1 => {
                block = "cut".into();
                cut = Cut::default();
            }
            "}" => match std::mem::take(&mut block).as_str() {
                "origin" => names.push(std::mem::take(&mut origin)),
                "actor" => cin.actors.push(std::mem::take(&mut actor)),
                "camera" => cin.cameras.push(std::mem::take(&mut camera)),
                "cut" => cin.cuts.push(std::mem::take(&mut cut)),
                _ => {}
            },
            "name" => match block.as_str() {
                "origin" => origin.0 = value().to_ascii_lowercase(),
                "actor" => actor.name = value().to_ascii_lowercase(),
                "camera" => camera.0 = value().to_ascii_lowercase(),
                _ => {}
            },
            "origin" => match block.as_str() {
                "origin" => origin.1 = vec3(number(1), number(2), number(3)),
                "actor" => actor.origin = vec3(number(1), number(2), number(3)),
                _ => {}
            },
            "yaw" => match block.as_str() {
                "origin" => origin.2 = number(1),
                "actor" => actor.yaw = number(1),
                _ => {}
            },
            "tiki" => actor.tiki = value().replace('\\', "/").to_ascii_lowercase(),
            "anim" => actor.anim = value().to_ascii_lowercase(),
            "alwaysspawn" => actor.always_spawn = value().eq_ignore_ascii_case("true"),
            "afterbehavior" => actor.remove_after = value().eq_ignore_ascii_case("remove"),
            "camfile" => camera.1 = value().to_ascii_lowercase(),
            "tocamera" => cut.camera = value().to_ascii_lowercase(),
            "frame" => cut.frame = number(1).max(0.) as u32,
            "fadeout" => cut.fade_out = number(1),
            "fadein" => cut.fade_in = number(1),
            _ => {}
        }
    }
    cin.origins = names;
    cin
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub position: Vec3,
    pub rotation: Quat,
    pub fov: f32,
}

/// One camera's path, a sample for each frame.
pub fn parse_kfc(text: &str) -> Vec<Sample> {
    let mut samples = Vec::new();
    let mut now = Sample { position: Vec3::ZERO, rotation: Quat::IDENTITY, fov: 45. };
    let mut inside = false;
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let Some(first) = words.next() else { continue };
        let mut next = || words.next().and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
        match first {
            "Frame" => inside = true,
            "position" => now.position = vec3(next(), next(), next()),
            "quaternion" => {
                let q = Quat::from_xyzw(next(), next(), next(), next());
                now.rotation = if q.length_squared() > 0.01 { q.normalize() } else { Quat::IDENTITY };
            }
            "fov" => now.fov = next(),
            "}" if inside => {
                samples.push(now);
                inside = false;
            }
            _ => {}
        }
    }
    samples
}

/// The path's state `frame` frames in. It holds at its ends.
pub fn sample(path: &[Sample], frame: f32) -> Option<Sample> {
    let last = path.len().checked_sub(1)?;
    let at = frame.clamp(0., last as f32);
    let a = at.floor() as usize;
    let (x, y) = (path[a], path[(a + 1).min(last)]);
    let t = at - a as f32;
    Some(Sample {
        position: x.position.lerp(y.position, t),
        rotation: x.rotation.slerp(y.rotation, t),
        fov: x.fov + (y.fov - x.fov) * t,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CIN: &str = "Origins\n{\n Origin\n {\n name \"Place\"\n origin 1 2 3\n yaw 90\n }\n}\nActors\n{\n Actor\n {\n name \"armA\"\n tiki \"char\\a.tik\"\n anim \"Cin-A\"\n alwaysSpawn true\n afterBehavior REMOVE\n origin -1 -2 -3\n yaw 45\n }\n}\nCameras\n{\n Camera\n {\n name \"c0\"\n camfile \"C0-File\"\n }\n Cut\n {\n toCamera \"c0\"\n frame 12\n fadeout 2\n fadein 20\n }\n}\n";

    #[test]
    fn a_cinematic_gives_its_cast_and_cuts() {
        let c = parse(CIN);
        assert_eq!(c.origins, [("place".to_owned(), vec3(1., 2., 3.), 90.)]);
        assert_eq!(c.actors.len(), 1);
        let a = &c.actors[0];
        assert_eq!((a.name.as_str(), a.tiki.as_str(), a.anim.as_str()), ("arma", "char/a.tik", "cin-a"));
        assert!(a.remove_after && a.always_spawn);
        assert_eq!((a.origin, a.yaw), (vec3(-1., -2., -3.), 45.));
        assert_eq!(c.cameras, [("c0".to_owned(), "c0-file".to_owned())]);
        assert_eq!((c.cuts[0].camera.as_str(), c.cuts[0].frame, c.cuts[0].fade_in), ("c0", 12, 20.));
    }

    #[test]
    fn a_camera_path_has_a_sample_per_frame_and_holds_at_its_ends() {
        let text = "//// note\nPath 0\n{\n framecount 2\n}\n\nFrame 0\n{\n position 0 0 0\n quaternion 0 0 0 1\n fov 40\n}\nFrame 1\n{\n position 2 0 0\n quaternion 0 0 0 1\n fov 60\n}\n";
        let path = parse_kfc(text);
        assert_eq!(path.len(), 2);
        let half = sample(&path, 0.5).unwrap();
        assert_eq!((half.position, half.fov), (vec3(1., 0., 0.), 50.));
        assert_eq!(sample(&path, 99.).unwrap().position, vec3(2., 0., 0.));
        assert!(sample(&[], 0.).is_none());
    }
}
