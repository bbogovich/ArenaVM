//! What each kind of enemy asks of a loaded model: timings, tags and its own drawing.
use super::*;

impl crate::games::alice::ant::Timing for Data {
    fn duration(&self, _: &str, clip: &str) -> f32 {
        self.clips[clip].duration()
    }
    fn frame(&self, _: &str, clip: &str) -> f32 {
        self.clips[clip].frame_time
    }
    fn speed(&self, _: &str, clip: &str) -> f32 {
        let c = &self.clips[clip];
        (c.distance * self.def.scale / c.duration()).max(1.)
    }
}
impl crate::games::alice::clockwork::Rig for Data {
    fn tag(&self, clip: &str, time: f32, tag: &str) -> Transform {
        let bone = self
            .skeleton
            .bones
            .iter()
            .position(|b| b.name == tag)
            .or_else(|| {
                (tag == "tag_barrel")
                    .then_some(self.card_muzzle.map(|(bone, _)| bone))
                    .flatten()
            })
            .expect("Actor tag validated at load");
        let pose = self.skeleton.global_pose(&self.clips[clip].sample(
            time,
            matches!(
                clip,
                "idle" | "ready" | "walk_slow" | "walk_norm" | "walk_fast"
            ),
        ));
        Transform {
            translation: pose[bone].translation * self.def.scale
                + self
                    .card_muzzle
                    .filter(|(b, _)| *b == bone && tag == "tag_barrel")
                    .map_or(Vec3::ZERO, |(_, p)| pose[bone].rotation * p),
            rotation: pose[bone].rotation,
        }
    }
}
impl Model {
    pub(super) fn imp_fork(&self, p: &crate::games::alice::fire_imp::Imp) -> Option<Transform> {
        let bone = self
            .data
            .skeleton
            .bones
            .iter()
            .position(|b| b.name == "tag_fork")?;
        let pose = self
            .data
            .skeleton
            .global_pose(&self.data.clips[p.clip()].sample(p.time, p.loops()));
        let rotation = Quat::from_rotation_z(p.yaw);
        Some(Transform {
            translation: p.feet + rotation * pose[bone].translation * self.data.def.scale * p.scale,
            rotation: rotation * pose[bone].rotation,
        })
    }
    pub(super) fn draw_clock(
        &mut self,
        piece: &crate::games::alice::clockwork::Automaton,
        fullbright: bool,
        material: &crate::games::alice::character::SkinMaterial,
    ) {
        let Some(transform) = piece.visual(&self.data) else {
            return;
        };
        let scale = piece.scale;
        let clip = &self.data.clips[piece.clip()];
        let time = if piece.frozen {
            piece.time.min(clip.frame_time * 8.)
        } else {
            piece.time
        };
        let local = clip.sample(time, piece.loops());
        let visual = self.data.events.visual(
            piece.clip(),
            time,
            clip.duration(),
            clip.frame_time,
            piece.loops(),
        );
        material.bind();
        self.draw_pose(
            &local,
            0.,
            piece.time,
            piece.health > 0.,
            transform,
            scale,
            fullbright,
            true,
            &visual,
            None,
        );
        if piece.frozen {
            self.draw_frozen();
        }
    }
    pub(super) fn draw_imp(
        &mut self,
        piece: &crate::games::alice::fire_imp::Imp,
        fullbright: bool,
        material: &crate::games::alice::character::SkinMaterial,
    ) {
        let scale = piece.visual_scale(&self.data);
        if scale <= 0. {
            return;
        }
        let clip = &self.data.clips[piece.clip()];
        let time = if piece.frozen {
            piece.time.min(clip.frame_time * 5.)
        } else {
            piece.time
        };
        let local = clip.sample(time, piece.loops());
        let visual = self.data.events.visual(
            piece.clip(),
            time,
            clip.duration(),
            clip.frame_time,
            piece.loops(),
        );
        material.bind();
        self.draw_pose(
            &local,
            0.,
            piece.time,
            piece.health > 0.,
            Transform {
                translation: piece.feet,
                rotation: Quat::from_rotation_z(piece.yaw),
            },
            scale,
            fullbright,
            true,
            &visual,
            None,
        );
        if piece.frozen {
            self.draw_frozen();
        }
    }
    pub(super) fn draw_chess(
        &mut self,
        piece: &crate::games::alice::chess::Piece,
        fullbright: bool,
        material: &crate::games::alice::character::SkinMaterial,
    ) {
        let scale = piece.visual_scale(&self.data);
        if scale <= 0. {
            return;
        }
        let clip = &self.data.clips[piece.clip()];
        let time = if piece.frozen {
            piece.time.min(clip.frame_time * 3.)
        } else {
            piece.time
        };
        let local = clip.sample(time, piece.loops());
        let visual = self.data.events.visual(
            piece.clip(),
            time,
            clip.duration(),
            clip.frame_time,
            piece.loops(),
        );
        material.bind();
        self.draw_pose(
            &local,
            0.,
            piece.time,
            piece.health > 0.,
            Transform {
                translation: piece.feet,
                rotation: Quat::from_rotation_z(piece.yaw),
            },
            scale,
            fullbright,
            true,
            &visual,
            None,
        );
        if piece.frozen {
            self.draw_frozen();
        }
    }
    pub(super) fn draw_ant(
        &mut self,
        ant: &crate::games::alice::ant::Ant,
        fullbright: bool,
        material: &crate::games::alice::character::SkinMaterial,
    ) {
        let scale = ant.visual_scale(&self.data);
        if scale <= 0. {
            return;
        }
        let clip = &self.data.clips[ant.clip()];
        let time = if ant.frozen {
            ant.time.min(clip.frame_time * 5.)
        } else {
            ant.time
        };
        let local = clip.sample(time, ant.loops());
        let visual = self.data.events.visual(
            ant.clip(),
            time,
            clip.duration(),
            clip.frame_time,
            ant.loops(),
        );
        material.bind();
        self.draw_pose(
            &local,
            0.,
            ant.time,
            ant.health > 0.,
            Transform {
                translation: ant.feet,
                rotation: Quat::from_rotation_z(ant.yaw),
            },
            scale,
            fullbright,
            true,
            &visual,
            None,
        );
        if ant.frozen {
            self.draw_frozen();
        }
        self.draw_electric(ant.electric);
    }
}

impl crate::games::alice::cards::Rig for Data {
    fn sever(&self) -> Option<&crate::games::alice::dismember::Recipe> {
        self.card_cut.as_ref()
    }
}
