//! The cast's saves: taking a snapshot, restoring it and adopting an older one.
use super::*;

impl Npcs {
    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            actors: self.actors.clone(),
            greetings: self.greetings,
            garden: self.garden.as_ref().map(|g|g.saved.clone()),
        }
    }
    pub fn restore(&mut self, s: &Snapshot) -> Result<()> {
        if let Some(g) = &self.garden { g.validate(s.garden.as_ref())?; }
        self.card_art.clear();
        self.snark_art.clear();
        self.burrow_art.clear();
        self.magma_art.clear();
        self.wildlife_art.clear();
        self.clock_art.clear();
        self.spores.clear();
        let mut matched = std::collections::BTreeSet::new();
        let maze = self.levels.iter().any(|r| matches!(r.id, "hedge1" | "tower1"));
        for b in &s.actors {
            let (index, a) = self
                .actors
                .iter_mut()
                .enumerate()
                .find(|(i, a)| !matched.contains(i) && a.spawn.saved_identity(&b.spawn, maze))
                .context("Saved NPC identity does not match map")?;
            if a.spawn != b.spawn {
                b.validate_save()?;
                matched.insert(index);
                continue; // Keep these formerly active precache actors in their fresh inactive state.
            }
            ensure!(
                a.guard.is_some() == b.guard.is_some(),
                "Saved NPC type changed"
            );
            b.validate_save()?;
            ensure!(
                b.ant.is_none() || a.ant.is_some(),
                "Saved Ant ownership changed"
            );
            ensure!(
                b.imp.is_none() || a.imp.is_some(),
                "Saved Fire Imp ownership changed"
            );
            let mut imp = b.imp.clone().or_else(|| {
                a.imp.as_ref().map(|_| {
                    crate::games::alice::fire_imp::Imp::new(
                        b.position(),
                        b.yaw,
                        b.spawn.scale,
                        index,
                        b.spawn.imp_spawn.is_none(),
                    )
                })
            });
            if let Some(p) = imp.as_mut().filter(|p| !p.active && p.launch.is_none()) {
                p.launch = a.imp.as_ref().and_then(|p| p.launch);
            }
            ensure!(
                b.clock.is_none() || a.clock.is_some(),
                "Saved Clockwork ownership changed"
            );
            let clock = b.clock.clone().or_else(|| {
                a.clock.as_ref().map(|_| {
                    crate::games::alice::clockwork::Automaton::new(
                        b.position(),
                        b.yaw,
                        b.spawn.scale,
                        index,
                        b.spawn.clock_spawn.is_none(),
                    )
                })
            });
            ensure!(
                b.resident.is_none() || a.resident.is_some(),
                "Resident ownership changed"
            );
            let resident = if let Some(b) = &b.resident {
                b.matches(
                    self.resident_initial[index]
                        .as_ref()
                        .context("Missing resident seed")?,
                )?;
                Some(b.clone())
            } else {
                self.resident_initial[index].clone().map(|mut p| {
                    match &mut p.body {
                        resident::Body::Boojum(c) => c.feet = b.position(),
                        resident::Body::Ladybug(c) => c.feet = b.position(),
                        resident::Body::Diamond(c) => c.feet = b.position(),
                        resident::Body::Card(c) => c.feet = b.position(),
                        resident::Body::Snark(c) => c.feet = b.position(),
                        resident::Body::Insect(c) => c.feet = b.position(),
                        resident::Body::Magma(c) => c.feet = b.position(),
                        resident::Body::Wildlife(c) => c.feet = b.position(),
                        resident::Body::Plant(_) => {}
                    };
                    p
                })
            };
            let model = a.model;
            ensure!(
                b.chess.is_none() || a.chess.is_some(),
                "Saved chess ownership changed"
            );
            let chess = b.chess.clone().or_else(|| {
                a.chess.as_ref().map(|current| {
                    let mut p = crate::games::alice::chess::Piece::new(
                        current.kind,
                        b.position(),
                        b.yaw,
                        b.spawn.scale,
                        index,
                    );
                    p.active = b.spawn.chess_spawn.is_none() && current.active;
                    p.script_wait = current.script_wait;
                    p
                })
            });
            // Older format-12 saves had inert Ant scenery. Keep its placement/identity;
            // the new controller starts there without replacing any saved live combat.
            let ant = b.ant.clone().or_else(|| {
                a.ant.as_ref().map(|current| {
                    let mut ant =
                        crate::games::alice::ant::Ant::new(current.id, current.corporal, b.position(), b.yaw);
                    ant.scale = b.spawn.scale;
                    ant.script_wait = current.script_wait;
                    ant
                })
            });
            ensure!(
                b.guide.is_none()
                    || a.guide
                        .as_ref()
                        .is_some_and(|g| Some(g.role) == b.guide.as_ref().map(|g| g.role)),
                "Companion ownership changed"
            );
            let guide = b.guide.clone().or_else(|| a.guide.clone());
            *a = b.clone();
            a.guide = guide;
            a.ant = ant;
            a.chess = chess;
            a.imp = imp;
            a.clock = clock;
            a.resident = resident;
            a.model = model;
            matched.insert(index);
        }
        for (index, actor) in self.actors.iter_mut().enumerate() {
            if !matched.contains(&index) && actor.spawn.resident_spawn.is_some() {
                actor.resident = self.resident_initial[index].clone();
            }
            if !matched.contains(&index)
                && actor.spawn.clock_spawn.is_some()
                && actor.clock.is_some()
            {
                actor.clock = Some(crate::games::alice::clockwork::Automaton::new(
                    actor.spawn.origin,
                    actor.spawn.yaw,
                    actor.spawn.scale,
                    index,
                    false,
                ));
                actor.footing = None;
                actor.yaw = actor.spawn.yaw;
            }
            if !matched.contains(&index) && actor.spawn.imp_spawn.is_some() && actor.imp.is_some() {
                let launch = actor.imp.as_ref().and_then(|p| p.launch);
                actor.imp = Some(crate::games::alice::fire_imp::Imp::new(
                    actor.spawn.origin,
                    actor.spawn.yaw,
                    actor.spawn.scale,
                    index,
                    false,
                ));
                actor.imp.as_mut().unwrap().launch = launch;
                actor.footing = None;
                actor.yaw = actor.spawn.yaw;
            }
            if !matched.contains(&index) && actor.spawn.chess_spawn.is_some() {
                if let Some(current) = &actor.chess {
                    let mut p = crate::games::alice::chess::Piece::new(
                        current.kind,
                        actor.spawn.origin,
                        actor.spawn.yaw,
                        actor.spawn.scale,
                        index,
                    );
                    p.active = false;
                    actor.chess = Some(p);
                    actor.footing = None;
                    actor.yaw = actor.spawn.yaw;
                }
            }
        }
        ensure!(
            self.actors
                .iter()
                .enumerate()
                .all(|(i, a)| matched.contains(&i)
                    || a.spawn.difficulty_variant
                    || a.spawn.chess_spawn.is_some()
                    || a.spawn.imp_spawn.is_some()
                    || a.spawn.clock_spawn.is_some()
                    || a.spawn.resident_spawn.is_some()),
            "Saved NPC cast does not match map"
        );
        if let Some(g)=&mut self.garden {g.restore(s.garden.as_ref(), &mut self.actors)?;}
        self.greetings = s.greetings;
        Ok(())
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub(super) garden: Option<garden::Saved>,
    pub(super) actors: Vec<Actor>,
    pub(super) greetings: u64,
}
impl Snapshot {
    /// The cast-identity half of `Npcs::restore` without loading any model: every saved actor
    /// must still be an authored placement of this visit (the identity old saves rely on), keep
    /// valid timers, and every current placement must be saved unless it is a difficulty
    /// variant. It assumes every placement's model loads, as it does in a normal run.
    pub fn matches_placements(&self, map: &Bsp, name: &str, entry: Option<&str>) -> Result<()> {
        let spawns = placements(map, name, entry, false);
        let mut matched = BTreeSet::new();
        for b in &self.actors {
            let (index, _) = spawns
                .iter()
                .enumerate()
                .find(|(i, s)| !matched.contains(i) && s.saved_identity(&b.spawn, matches!(name, "hedge1" | "tower1")))
                .context("Saved NPC identity does not match map")?;
            b.validate_save()?;
            matched.insert(index);
        }
        ensure!(
            spawns.iter().enumerate().all(|(i, s)| matched.contains(&i)
                || s.difficulty_variant
                || s.chess_spawn.is_some()
                || s.imp_spawn.is_some()
                || s.clock_spawn.is_some()
                || s.resident_spawn.is_some()),
            "Saved NPC cast does not match map"
        );
        Ok(())
    }
    /// Whether a registered controller owns any actor of this saved cast: the cast that save
    /// describes was made before the controller took those actors over (F2 step 7).
    pub fn owned_by(&self, registrations: &[&'static crate::games::alice::levels::Registration]) -> bool {
        self.actors.iter().any(|a| {
            registrations
                .iter()
                .any(|r| (r.owns_npc)(&a.spawn.name, &a.spawn.model))
        })
    }
    /// The saved cast after registered controllers took actors over. `fresh` is the cast a new
    /// visit spawns, which `Npcs::restore` then accepts exactly. Owned actors, and actors the
    /// save lacks, start fresh; every other actor keeps its saved state, matched by its authored
    /// placement like `Npcs::restore` does. A saved actor no placement matches is dropped.
    pub fn adopt(
        &self,
        fresh: Snapshot,
        registrations: &[&'static crate::games::alice::levels::Registration],
    ) -> Snapshot {
        let mut taken = BTreeSet::new();
        let actors = fresh
            .actors
            .into_iter()
            .map(|new| {
                let owned = registrations
                    .iter()
                    .any(|r| (r.owns_npc)(&new.spawn.name, &new.spawn.model));
                let saved = (!owned)
                    .then(|| {
                        self.actors
                            .iter()
                            .enumerate()
                            .find(|(i, a)| !taken.contains(i) && a.spawn == new.spawn)
                    })
                    .flatten();
                match saved {
                    Some((index, saved)) => {
                        taken.insert(index);
                        // The model index belongs to this load; everything else is saved state.
                        Actor {
                            model: new.model,
                            ..saved.clone()
                        }
                    }
                    None => new,
                }
            })
            .collect();
        Snapshot {
            garden: self.garden.clone(),
            actors,
            greetings: self.greetings,
        }
    }
    pub fn import_guards(&self, encounters: &mut crate::games::alice::encounters::Encounters) {
        for old in &self.actors {
            if let Some(saved) = &old.guard {
                for actor in &mut encounters.actors {
                    if let crate::games::alice::encounters::Enemy::Guard(g) = &mut actor.enemy {
                        if old.spawn.origin.distance(g.feet) < 1. {
                            *g = saved.clone();
                        }
                    }
                }
            }
        }
    }
}
