//! Stable placed/spawned actors. Faction damage is resolved by this owner, not generic NPCs.
use super::{chess_visit::Flight, *};
use crate::games::alice::{combat::{DamageKind, Feedback, Hit}};
pub(super) type Actor = chess_visit::Actor<BASE>;
impl Actor {
    pub fn validate(&self) -> Result<()> {
        self.piece.validate()?;
        self.validate_motion(9)
    }
}
pub(super) fn load(map: &Bsp) -> Result<Vec<Actor>> {
    chess_visit::load(map, |a, spawned| {
        let red = !a.white;
        a.piece.active = !spawned && a.name != "pawn_npc2";
        a.piece.script_wait = !red || a.name == "red_knight_bully";
        a.floor = match a.name.as_str() {
            "bishop_instructor1" => 125.,
            "knight_instructor1" => 150.,
            "rook_guard1" => 180.,
            _ => 0.,
        };
        a.damageable = red;
        a.counted = matches!(
            a.name.as_str(),
            "red_bishop2" | "red_knight3" | "red_pawn3" | "red_pawn_bully"
        );
    })
}
impl Cast<BASE> for Realm {
    type Data = data::Data;
    const WALK_RESTARTS_CLIP: bool = false;
    fn actors(&self) -> &[Actor] {
        &self.saved.cast
    }
    fn parts(&mut self) -> (&mut [Actor], &data::Data) {
        (&mut self.saved.cast, &self.data)
    }
    fn place(&self, name: &str) -> Transform {
        self.data.point(name)
    }
}
impl Realm {
    pub(super) fn cast_event(&mut self, n: &str) -> bool {
        let source = match n {
            "red_pawns1_thread" => "spawn_red_pawn1",
            "red_pawns2_thread" => "spawn_red_pawn2",
            "red_pawns3_thread" => "spawn_red_pawn3",
            "red_pawns4_thread" => "spawn_red_pawn4",
            "red_pawns5_thread" => "spawn_red_pawn5",
            "red_knight1_thread" => "spawn_red_knight1",
            "red_knight2_thread" => "spawn_red_knight2",
            "red_knight3_thread" => "spawn_red_knight3",
            "red_bishop1_thread" => "spawn_red_bishop1",
            "rook_guard1_attacked_thread" => "spawn_red_bishop2",
            "white_pawn_bullied_thread" => "spawn_red_pawn_bully",
            "pawn_npc1_thread" => "",
            _ => return false,
        };
        if !self.fire(n) {
            return true;
        }
        self.spawn(source);
        match n {
            "pawn_npc1_thread" => self.walk("pawn_npc1", &["pawn_npc1_dest1"], true, false),
            "red_bishop1_thread" => self.walk("pawn_npc2", &["pawn_npc2_dest1"], false, true),
            "red_knight1_thread" => {
                if let Some(a) = self.actor_mut("pawn_npc2") {
                    a.piece.health = a.piece.health.min(10.);
                    a.damageable = true;
                }
                if let Some(a) = self.actor_mut("red_knight1") {
                    a.foe = Some("pawn_npc2".into());
                }
            }
            "rook_guard1_attacked_thread" => {
                self.walk("red_bishop2", &["red_bishop2_dest1"], false, true);
                if let Some(a) = self.actor_mut("red_bishop2") {
                    a.foe = Some("rook_guard1".into());
                }
                if let Some(a) = self.actor_mut("rook_guard1") {
                    a.damageable = true;
                    a.piece.script_wait = false;
                    a.foe = Some("red_bishop2".into());
                }
            }
            "white_pawn_bullied_thread" => {
                self.saved.gang = Some(self.saved.age);
                if let Some(a) = self.actor_mut("red_knight_bully") {
                    a.piece.script_wait = false;
                }
                self.walk(
                    "pawn_victim",
                    &["pawn_victim_dest1", "pawn_victim_dest2"],
                    true,
                    false,
                );
            }
            _ => {}
        }
        true
    }
    pub(super) fn fight(&mut self, c: &mut crate::games::alice::level::Combat<'_>) -> Feedback {
        if c.dt <= 0. || self.scripted() {
            return Feedback::default();
        }
        let dt = c.dt.min(0.1);
        let mut out = Feedback {
            damage: std::mem::take(&mut self.saved.damage),
            ..Default::default()
        };
        let roster = chess_visit::roster(&self.saved.cast);
        let mut hits = Vec::new();
        for a in &mut self.saved.cast {
            if a.walk.is_some() {
                continue;
            }
            if a.piece.active && a.piece.health > 0. {
                let body = a.piece.target(a.id());
                let pad = self.data.pads.iter().find(|pad| {
                    pad.volume
                        .trace(body.center, body.center, body.half)
                        .start_solid
                });
                if let Some(pad) = pad {
                    if a.pad != Some(pad.id) {
                        a.pad = Some(pad.id);
                        a.flight = Some(Flight {
                            velocity: pad.velocity,
                            time: 0.,
                        });
                    }
                } else {
                    a.pad = None;
                }
                if let Some(f) = &mut a.flight {
                    f.time += dt;
                    f.velocity.z -= 800. * dt;
                    let trace =
                        c.world
                            .sweep(body.center, body.center + f.velocity * dt, body.half);
                    if !trace.start_solid {
                        a.piece.feet += f.velocity * dt * trace.fraction;
                    }
                    a.piece.time += dt;
                    if trace.start_solid || trace.fraction < 1. || f.time >= 10. {
                        a.flight = None;
                    } else {
                        continue;
                    }
                }
            }
            let target = chess_visit::engage(a, dt, &roster, c, &self.data, &mut hits, &mut out);
            if a.counted && a.piece.active && a.piece.health > 0. && !a.piece.script_wait {
                let sight = c
                    .world
                    .sweep(a.piece.target(a.id()).center, target, Vec3::splat(0.5));
                if sight.start_solid || sight.fraction < 1. || target.distance(a.piece.feet) > 800.
                {
                    a.unseen = (a.unseen + dt).min(10.);
                } else {
                    a.unseen = 0.;
                }
                // The native callback runs after enemy loss in combat mode (2).
                // PVS only refreshes the separate idle mode (1); it does not block this callback.
                if a.unseen >= 10. {
                    a.idle = (a.idle + dt).min(5.);
                } else {
                    a.idle = 0.;
                }
                if a.idle >= 5. {
                    a.piece.hit(Hit {
                        id: a.id(),
                        damage: 1000.,
                        kind: DamageKind::Other,
                        knockback: Vec3::ZERO,
                    });
                }
            }
        }
        for h in hits {
            self.cast_hit(h);
        }
        let deaths = self
            .saved
            .cast
            .iter()
            .filter(|a| a.counted && a.piece.health == 0.)
            .count();
        if !self.saved.knight_gate && deaths >= if self.saved.gang.is_some() { 8 } else { 4 } {
            self.saved.knight_gate = true;
            self.saved.knight_opened = Some(self.saved.age);
        }
        if self.saved.spikes_off.is_none()
            && self
                .saved
                .cast
                .iter()
                .filter(|a| a.name == "red_bishop1" && a.piece.health == 0.)
                .count()
                == 2
        {
            self.saved.spikes_off = Some(self.saved.age);
        }
        out
    }
}
