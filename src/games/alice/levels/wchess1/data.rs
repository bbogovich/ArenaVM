use super::{
    chess_visit::{at, Pad},
    *,
};
use crate::games::alice::{ant::Timing, fortress::spline::Spline};
use std::collections::BTreeMap;

pub(super) struct Data {
    pub pads: Vec<Pad>,
    pub lever_duration: f32,
    pub points: BTreeMap<String, Transform>,
    pub cameras: BTreeMap<String, Spline>,
    pub volumes: BTreeMap<String, Collider>,
    pub clips: chess_visit::Clips,
    pub difficulty: crate::games::alice::powerups::Difficulty,
}
impl Data {
    pub fn load(a: &mut Assets, map: &Bsp) -> Result<Self> {
        let (mut points, mut volumes) = chess_visit::markers(map)?;
        for (kind, count) in [("bishop", 34), ("knight", 31)] {
            for i in 1..=count {
                for suffix in ["", "_path"] {
                    ensure!(
                        points.contains_key(&format!("{kind}{i}{suffix}")),
                        "Missing chess square {kind}{i}{suffix}"
                    );
                }
            }
        }
        points.insert("bell_lever".into(), at(&map.entities[1185]));
        points.insert("water_lever".into(), at(&map.entities[1210]));
        let e = &map.entities[292];
        volumes.insert(
            "bishop_retry".into(),
            Collider::model(map, 102, at(e).translation, Quat::IDENTITY, false)?,
        );
        let mut pads = Vec::new();
        for (id, e) in map.entities.iter().enumerate() {
            if e.get("classname").map(String::as_str) != Some("trigger_push")
                || e.get("spawnflags")
                    .and_then(|s| s.parse::<u32>().ok())
                    .unwrap_or(0)
                    & 8
                    != 0
            {
                continue;
            }
            let origin = at(e).translation;
            if let Some(target) = e.get("target").and_then(|t| points.get(t)) {
                if let Some(velocity) =
                    crate::traversal::launch_velocity(origin, target.translation)
                {
                    let model = e["model"].trim_start_matches('*').parse()?;
                    pads.push(Pad {
                        id,
                        volume: Collider::model(map, model, origin, Quat::IDENTITY, false)?,
                        velocity,
                    });
                }
            }
        }
        let cameras = chess_visit::tracks(
            a,
            "wchess1_",
            &[
                "gate_camera1",
                "gate_camera2",
                "bishop_camera1a",
                "bishop_camera1b",
                "bishop_camera1c",
                "bishop_camera2",
                "quad_camera1",
                "knight_camera1",
                "knight_camera2",
                "water_camera1",
                "water_camera2",
            ],
        )?;
        let mut clips = BTreeMap::new();
        chess_visit::piece_clips(a, &mut clips)?;
        chess_visit::clips(a, "alice", &["idle", "walk", "run"], &mut clips)?;
        let lever = crate::tan::Model::parse(&a.read("models/lever1/pull.tan")?)?;
        let lever_duration = lever.frame_time * lever.surfaces[0].frames.len() as f32;
        Ok(Self {
            lever_duration,
            pads,
            points,
            cameras,
            volumes,
            clips,
            difficulty: map.difficulty,
        })
    }
    pub fn point(&self, n: &str) -> Transform {
        self.points[n]
    }
    pub fn square(&self, piece: Piece, number: u8) -> Vec3 {
        self.point(&format!("{}{number}_path", piece.name()))
            .translation
    }
    pub fn camera(&self, n: &str, t: f32) -> crate::games::alice::cinematic::Camera {
        let p = self.cameras[n].sample(t.max(0.), false);
        crate::games::alice::cinematic::Camera::look(
            p.translation,
            p.translation + p.rotation * Vec3::X,
        )
    }
}
impl Timing for Data {
    fn duration(&self, m: &str, c: &str) -> f32 {
        self.clips[&format!("{m}/{c}")].0
    }
    fn frame(&self, m: &str, c: &str) -> f32 {
        self.clips[&format!("{m}/{c}")].1
    }
    fn speed(&self, m: &str, c: &str) -> f32 {
        self.clips[&format!("{m}/{c}")].2
    }
}
