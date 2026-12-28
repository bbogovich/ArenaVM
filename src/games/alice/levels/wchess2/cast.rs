//! Stable placed/spawned actors. Faction damage is resolved by this owner, not generic NPCs.
use super::*;
use crate::games::alice::combat::Feedback;
pub(super) type Actor = chess_visit::Actor<BASE>;
impl Actor {
    pub fn validate(&self) -> Result<()> {
        let mut ordinary = self.piece.clone();
        ensure!(
            self.piece.health.is_finite()
                && self.piece.health >= 0.
                && self.piece.health
                    <= if self.white && self.name.starts_with("battle") {
                        10000.
                    } else {
                        self.piece.kind.health()
                    },
            "Invalid Castling actor health"
        );
        ordinary.health = ordinary.health.min(ordinary.kind.health());
        ordinary.validate()?;
        self.validate_motion(10)
    }
}
pub(super) fn load(map: &Bsp) -> Result<Vec<Actor>> {
    chess_visit::load(map, |a, spawned| {
        a.piece.active = !spawned;
        a.piece.script_wait = !spawned;
        if a.white && a.name.starts_with("battle") {
            a.piece.health = 10000.;
        }
        a.floor = if a.name.starts_with("w_rook") {
            10.
        } else {
            0.
        };
    })
}
impl Cast<BASE> for Castle {
    type Data = data::Data;
    const WALK_RESTARTS_CLIP: bool = true;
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
impl Castle {
    pub(super) fn cast_event(&mut self, n: &str) -> bool {
        if n == "start_battle_group1_thread" || n == "start_battle_group2_thread" {
            if !self.fire(n) {
                return true;
            }
            let group = if n.contains("group1") { 1 } else { 2 };
            self.spawn(&format!("spawn_battle_group{group}"));
            let pairs: &[(&str, &str)] = if group == 1 {
                &[
                    ("battle1_w_knight1", "battle1_r_bishop1"),
                    ("battle1_w_bishop1", "battle1_r_rook1"),
                ]
            } else {
                &[
                    ("battle2_w_knight1", "battle2_r_rook1"),
                    ("battle2_w_bishop1", "battle2_r_knight1"),
                    ("battle2_w_pawn1", "battle2_r_pawn1"),
                    ("battle2_w_pawn2", "battle2_r_pawn2"),
                ]
            };
            for &(x, y) in pairs {
                for (one, other) in [(x, y), (y, x)] {
                    if let Some(a) = self.actor_mut(one) {
                        a.foe = Some(other.into());
                        a.piece.script_wait = false;
                    }
                }
            }
            // Source death counters reference absent actors. Do not invent completed gates.
            return true;
        }
        if let Some(group) = n
            .strip_prefix("enemy_group")
            .and_then(|v| v.strip_suffix("_thread"))
        {
            if !self.group_ready(group) {
                return true;
            }
            self.fire(n);
            self.spawn(&format!("spawn_enemy_group{group}"));
            return true;
        }
        false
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
            if a.walk.is_none() {
                chess_visit::engage(a, dt, &roster, c, &self.data, &mut hits, &mut out);
            }
        }
        for h in hits {
            self.cast_hit(h);
        }
        out
    }
}
