//! The running cast of a map: ownership, updates, targets, hits and talk.
use super::*;

pub struct Npcs {
    pub(super) attack_fx: std::rc::Rc<attack_fx::Art>,
    /// Battle Royale places enemies above a player-only ceiling.
    pub(super) actor_world: Option<World>,
    pub(super) garden: Option<garden::Logic>,
    pub(super) resident_ambushes: Vec<resident_spawns::Ambush>,
    pub(super) resident_initial: Vec<Option<resident::Resident>>,
    pub(super) acorn: Option<Prop>,
    pub(super) resident_diamond: Option<Prop>,
    pub(super) thorn: Option<Prop>,
    pub(super) spore: Option<crate::particles::Attached>,
    pub(super) spores: BTreeMap<(usize, u32), crate::particles::Attached>,
    pub(super) clock_ambushes: Vec<clock_spawns::Ambush>,
    pub(super) clock_prop: Option<Prop>,
    pub(super) clock_trail: Option<crate::particles::Attached>,
    pub(super) clock_art: BTreeMap<usize, clock_art::Art>,
    pub(super) card_art: BTreeMap<usize, card_art::Art>,
    pub(super) snark_art: BTreeMap<usize, snark_art::Art>,
    pub(super) magma_art: BTreeMap<usize, magma_art::Art>,
    pub(super) wildlife_art: BTreeMap<usize, wildlife_art::Art>,
    pub(super) magma_fire: Option<crate::particles::Attached>,
    pub(super) burrow_art: BTreeMap<usize, burrow_art::Art>,
    pub(super) snark_props: BTreeMap<crate::games::alice::snark::Kind, snark_art::Projectiles>,
    pub(super) card_props: BTreeMap<crate::games::alice::cards::Kind, card_art::Projectiles>,
    pub(super) imp_ambushes: Vec<imp_spawns::Ambush>,
    pub(super) imp_debris: Vec<Prop>,
    pub(super) chess_ambushes: Vec<chess_spawns::Ambush>,
    pub(super) pupil_path: Vec<Vec3>,
    pub(super) companion_routes: companions::Routes,
    pub(super) scene_hidden: BTreeSet<String>,
    pub(super) owns_village: bool,
    // Retain legacy decorative identities in snapshots; the encounter owns their live actor.
    pub(super) owns_duchess: bool,
    pub(super) owns_ladybugs: bool,
    pub(super) owns_pandemonium: bool,
    pub(super) owns_school_first: bool,
    pub(super) owns_school2: bool,
    /// Registered controllers serving this visit; they own the actors `owns_npc` names.
    pub(super) levels: Vec<&'static crate::games::alice::levels::Registration>,
    pub(super) ant_shots: Option<[crate::games::alice::weapons::Prop; 2]>,
    pub(super) models: Vec<Model>,
    pub(super) actors: Vec<Actor>,
    pub(super) material: crate::games::alice::character::SkinMaterial,
    pub greetings: u64,
}

impl Npcs {
    pub(crate) fn check_school2_ownership(&self) -> Result<()> {
        let diamonds = self
            .actors
            .iter()
            .filter(|a| a.spawn.model == "cardguard_diamond")
            .collect::<Vec<_>>();
        ensure!(
            self.owns_school2
                && diamonds.len() == 6
                && diamonds.iter().all(|a| self.registry_owns(a)),
            "School2 decorative Diamonds overlap combat ownership"
        );
        Ok(())
    }
    /// Whether a registered controller owns this placed actor.
    pub(super) fn registry_owns(&self, actor: &Actor) -> bool {
        (self.owns_village
            && matches!(
                actor.spawn.name.as_str(),
                "rabbit_actor1"
                    | "cat_hole1"
                    | "knife_cat"
                    | "cat_shrink1"
                    | "essence_cat"
                    | "bridge_cat"
            ))
            || (self.owns_ladybugs && crate::games::alice::pool::cinema::owns(&actor.spawn.name))
            || (self.owns_school_first && crate::games::alice::school::cinema::owns(&actor.spawn.name))
            || (self.owns_school2 && (actor.spawn.model == "cardguard_diamond" || actor.spawn.name == "dice_cat"))
            || self
                .levels
                .iter()
                .any(|r| (r.owns_npc)(&actor.spawn.name, &actor.spawn.model))
    }
    pub fn scene_hidden(&mut self, names: &[&str]) {
        self.scene_hidden = names.iter().map(|n| n.to_string()).collect();
    }
    pub fn scene_place(&mut self, name: &str, pose: Transform) {
        if let Some(a) = self.actors.iter_mut().find(|a| a.spawn.name == name) {
            // Rebuild the location after old saves without resetting the actor's
            // later turns toward Alice every frame at an unchanged marker.
            if a.footing
                .is_none_or(|p| p.distance_squared(pose.translation) > 1.)
            {
                a.yaw = pose.rotation.to_euler(EulerRot::ZYX).0;
            }
            a.footing = Some(pose.translation);
            a.falling = 0.;
        }
    }

    pub fn notarget(&mut self, value: bool) {
        for p in self.actors.iter_mut().filter_map(|a| a.resident.as_mut()) {
            p.notarget(value);
        }
        for p in self.actors.iter_mut().filter_map(|a| a.clock.as_mut()) {
            p.notarget = value;
        }
        for p in self.actors.iter_mut().filter_map(|a| a.imp.as_mut()) {
            p.notarget = value;
        }
        for p in self.actors.iter_mut().filter_map(|a| a.chess.as_mut()) {
            p.notarget = value;
        }
        for ant in self.actors.iter_mut().filter_map(|a| a.ant.as_mut()) {
            ant.notarget = value;
        }
        for guard in self.actors.iter_mut().filter_map(|a| a.guard.as_mut()) {
            guard.notarget = value;
        }
    }
    pub fn lights(&self) -> Vec<crate::lighting::Light> {
        self.actors
            .iter()
            .filter_map(|a| a.clock.as_ref())
            .flat_map(|p| p.fists.iter())
            .map(|f| crate::lighting::Light {
                position: f.position,
                color: vec3(1., 0.7, 0.2),
                radius: 170.,
                only_models: false,
                flare: false,
            })
            .chain(
                self.actors
                    .iter()
                    .filter_map(|a| a.resident.as_ref())
                    .filter(|p| p.active)
                    .flat_map(|p| match &p.body {
                        resident::Body::Insect(g)
                            if g.kind == crate::games::alice::burrow::Kind::Larva && g.health > 0. =>
                        {
                            vec![crate::lighting::Light {
                                position: g.feet + Vec3::Z * 10.,
                                color: vec3(0.25, 0., 0.),
                                radius: 50.,
                                only_models: false,
                                flare: false,
                            }]
                        }
                        resident::Body::Card(g) => g
                            .shots
                            .iter()
                            .map(|s| crate::lighting::Light {
                                position: s.position,
                                color: vec3(1., 0.2, 0.2),
                                radius: 150.,
                                only_models: false,
                                flare: false,
                            })
                            .collect::<Vec<_>>(),
                        resident::Body::Snark(g) if g.kind == crate::games::alice::snark::Kind::Fire => g
                            .shots
                            .iter()
                            .map(|s| crate::lighting::Light {
                                position: s.position,
                                color: vec3(1., 0.45, 0.1),
                                radius: 120.,
                                only_models: false,
                                flare: false,
                            })
                            .collect(),
                        _ => Vec::new(),
                    }),
            )
            .chain(self.actors.iter().filter_map(|a| {
                let p = a.resident.as_ref()?;
                let resident::Body::Card(g) = &p.body else {
                    return None;
                };
                let data = &self.models[a.model].data;
                if !p.active
                    || g.kind != crate::games::alice::cards::Kind::Heart
                    || !(g.phase == crate::games::alice::cards::Phase::Charge
                        || (g.phase == crate::games::alice::cards::Phase::Slam
                            && g.time < 44. * data.clips[g.clip()].frame_time))
                {
                    return None;
                }
                let tag = crate::games::alice::clockwork::Rig::tag(data, g.clip(), g.time, "tag_barrel");
                Some(crate::lighting::Light {
                    position: g.feet + Quat::from_rotation_z(g.yaw) * tag.translation * g.scale,
                    color: vec3(1., 0.2, 0.2),
                    radius: 100.,
                    only_models: false,
                    flare: false,
                })
            }))
            .collect()
    }
    pub fn chess_threats(&mut self, threatens: impl Fn(&combat::Target) -> bool) {
        for (id, actor) in self.actors.iter_mut().enumerate() {
            if let Some(p) = &mut actor.chess {
                p.threatened(threatens(&p.target(id)));
            }
        }
    }
    pub fn summon(&mut self, target: Option<combat::Target>) {
        for a in &mut self.actors {
            if let Some(p) = &mut a.resident {
                p.opponents().summon = target;
            }
            if let Some(p) = &mut a.clock {
                p.opponents.summon = target;
            }
            if let Some(p) = &mut a.imp {
                p.opponents.summon = target;
            }
            if let Some(p) = &mut a.chess {
                p.opponents.summon = target;
            }
            if let Some(ant) = &mut a.ant {
                ant.opponents.summon = target;
            }
            if let Some(g) = &mut a.guard {
                g.opponents.summon = target;
            }
        }
    }
    pub fn provoke_summon(&mut self, id: usize) {
        if let Some(p) = self.actors.get_mut(id).and_then(|a| a.resident.as_mut()) {
            p.opponents().demon = true;
        }
        if let Some(p) = self.actors.get_mut(id).and_then(|a| a.clock.as_mut()) {
            p.opponents.demon = true;
        }
        if let Some(p) = self.actors.get_mut(id).and_then(|a| a.imp.as_mut()) {
            p.opponents.demon = true;
        }
        if let Some(p) = self.actors.get_mut(id).and_then(|a| a.chess.as_mut()) {
            p.opponents.demon = true;
        }
        if let Some(a) = self.actors.get_mut(id).and_then(|a| a.ant.as_mut()) {
            a.opponents.demon = true;
        }
        if let Some(g) = self.actors.get_mut(id).and_then(|a| a.guard.as_mut()) {
            g.opponents.demon = true;
        }
    }
    pub fn companions(&self) -> Vec<crate::games::alice::level::CompanionContact> {
        self.actors.iter().filter_map(|a| a.guide.as_ref().map(|g| crate::games::alice::level::CompanionContact {
            name: a.spawn.name.clone(), feet: a.position(), half: vec3(16.,16.,30.)*a.spawn.scale,
            visible: g.visible(), holding: g.holding(),
        })).collect()
    }
    pub fn level_patrols(&mut self, levels: &[crate::games::alice::level::Slot]) {
        for level in levels {
            let names = level.ctl.patrols();
            if names.is_empty() { continue; }
            for actor in &mut self.actors {
                if names.contains(&actor.spawn.name.as_str()) {
                    if let Some(resident) = &mut actor.resident {
                        if let resident::Body::Ladybug(b) = &mut resident.body {
                            b.patrol_started = true;
                        }
                    }
                }
            }
        }
    }
    /// Idempotent map-driven spawns, shared by play and route verification.
    pub fn activate_levels(&mut self, levels: &[crate::games::alice::level::Slot]) {
        let ids: BTreeSet<_> = levels.iter().flat_map(|l| l.ctl.active_npcs()).collect();
        for a in &mut self.actors {
            if a.spawn.clock_spawn.is_some_and(|id| ids.contains(&id)) {
                if let Some(c) = &mut a.clock { c.active = true; c.spawn_delay = None; }
            }
        }
    }
    pub fn update(&mut self, dt: f32, world: &World, eye: Vec3) -> combat::Feedback {
        let mut _profile = crate::frame_profile::span("npcs");
        if dt <= 0. { _profile.cancel(); }
        if let Some(mut actors) = self.actor_world.take() {
            actors.copy_dynamic_from(world);
            let result = self.update_cast(dt, &actors, eye);
            self.actor_world = Some(actors);
            result
        } else {
            self.update_cast(dt, world, eye)
        }
    }
    pub(super) fn update_cast(&mut self, dt: f32, world: &World, eye: Vec3) -> combat::Feedback {
        let mut feedback = combat::Feedback::default();
        if let Some(g)=&mut self.garden {g.update(dt,world,eye,&mut self.actors,&self.models);}
        self.companion_routes
            .update(&mut self.actors, dt, world, eye, |index, clip| {
                let d = &self.models[index].data;
                d.clips[clip].distance * d.def.scale / d.clips[clip].duration()
            });
        if dt.is_finite() && dt > 0. {
            for ambush in &self.resident_ambushes {
                if !ambush.touches(eye) {
                    continue;
                }
                for actor in &mut self.actors {
                    if let Some(p) = &mut actor.resident {
                        if ambush.wake.contains(&actor.spawn.name) {
                            p.awake = true;
                        }
                        if ambush.patrols.contains(&actor.spawn.name) {
                            if let resident::Body::Ladybug(b) = &mut p.body {
                                b.patrol_started = true;
                            }
                        }
                    }

                    if let (Some(id), Some(p)) =
                        (actor.spawn.resident_spawn, actor.resident.as_mut())
                    {
                        if !p.active && p.delay.is_none() {
                            if let Some((_, delay)) =
                                ambush.receivers.iter().find(|(e, _)| *e == id)
                            {
                                p.delay = Some(*delay);
                            }
                        }
                    }
                }
            }
            for ambush in &self.clock_ambushes {
                if !ambush.touches(eye) {
                    continue;
                }
                for actor in &mut self.actors {
                    if let (Some(id), Some(imp)) = (actor.spawn.clock_spawn, actor.clock.as_mut()) {
                        if !imp.active && imp.spawn_delay.is_none() {
                            if let Some((_, delay)) =
                                ambush.receivers.iter().find(|(entity, _)| *entity == id)
                            {
                                imp.spawn_delay = Some(*delay);
                            }
                        }
                    }
                }
            }
            for ambush in &self.imp_ambushes {
                if !ambush.touches(eye) {
                    continue;
                }
                for actor in &mut self.actors {
                    if let (Some(id), Some(imp)) = (actor.spawn.imp_spawn, actor.imp.as_mut()) {
                        if !imp.active && imp.spawn_delay.is_none() {
                            if let Some((_, delay)) =
                                ambush.receivers.iter().find(|(entity, _)| *entity == id)
                            {
                                imp.spawn_delay = Some(*delay);
                            }
                        }
                    }
                }
            }
            for ambush in &self.chess_ambushes {
                if ambush.touches(eye) {
                    for actor in &mut self.actors {
                        if actor
                            .spawn
                            .chess_spawn
                            .is_some_and(|id| ambush.suppress.contains(&id))
                        {
                            if let Some(p) = &mut actor.chess {
                                if !p.active && p.spawn_delay.is_none() {
                                    p.suppressed = true;
                                }
                            }
                        }
                        if actor
                            .spawn
                            .chess_spawn
                            .is_some_and(|id| ambush.entities.contains(&id))
                        {
                            if let Some(p) = &mut actor.chess {
                                if !p.active && !p.suppressed && p.spawn_delay.is_none() {
                                    p.spawn_delay = Some(ambush.delay);
                                }
                            }
                        }
                    }
                }
            }
        }
        for actor in &mut self.actors {
            actor.electric = (actor.electric - dt.max(0.)).max(0.);
            if (self.owns_ladybugs && crate::games::alice::pool::cinema::owns(&actor.spawn.name))
                || (self.owns_school_first && crate::games::alice::school::cinema::owns(&actor.spawn.name))
                || (self.owns_school2 && (actor.spawn.model == "cardguard_diamond" || actor.spawn.name == "dice_cat"))
                || self
                    .levels
                    .iter()
                    .any(|r| (r.owns_npc)(&actor.spawn.name, &actor.spawn.model))
                || (self.owns_duchess
                    && matches!(
                        actor.spawn.name.as_str(),
                        "billthelizard" | "mockturtle" | "walkyrocks"
                    ))
                || (self.owns_ladybugs && actor.spawn.model == "c_ladybug")
                || (self.owns_pandemonium
                    && (actor.spawn.model.starts_with("cardguard_")
                        || matches!(
                            actor.spawn.name.as_str(),
                            "airship_gnome"
                                | "elder_gnome1"
                                | "leave_gnome"
                                | "minecart_torchgnome1"
                                | "minecart_torchgnome2"
                                | "minecart_torchgnome3"
                        )))
            {
                continue;
            }
            if actor.guide.is_some() {
                continue;
            }
            actor.ground(dt, world, &self.models[actor.model].data.meta);
            if let Some(p) = &mut actor.resident {
                p.update(
                    dt,
                    world,
                    eye,
                    &self.models[actor.model].data,
                    &mut feedback,
                );
                actor.yaw = p.yaw();
                continue;
            }
            if let Some(p) = &mut actor.clock {
                p.update(
                    dt,
                    world,
                    eye,
                    &self.models[actor.model].data,
                    &mut feedback,
                );
                actor.yaw = p.yaw;
                continue;
            }
            if let Some(p) = &mut actor.imp {
                p.update(
                    dt,
                    world,
                    eye,
                    &self.models[actor.model].data,
                    &mut feedback,
                );
                actor.yaw = p.yaw;
                continue;
            }
            if let Some(piece) = &mut actor.chess {
                piece.update(
                    dt,
                    world,
                    eye,
                    &self.models[actor.model].data,
                    &mut feedback,
                );
                actor.yaw = piece.yaw;
                continue;
            }
            if let Some(ant) = &mut actor.ant {
                ant.update(
                    dt,
                    world,
                    eye,
                    &self.models[actor.model].data,
                    &mut feedback,
                );
                actor.yaw = ant.yaw;
                continue;
            }
            if let Some(guard) = &mut actor.guard {
                let events = guard.advance(
                    dt,
                    world,
                    eye,
                    self.models[actor.model].data.combat.unwrap(),
                );
                actor.yaw = guard.yaw;
                feedback.summon_hits.extend(events.summon_hits);
                feedback.damage += events.damage;
                feedback.impulse += events.impulse;
                feedback.spatial_sounds.extend(
                    events
                        .sounds
                        .into_iter()
                        .map(|s| (s, guard.target(0).center)),
                );
                feedback.spatial_sounds.extend(events.spatial_sounds);
            } else if actor.spawn.name == "return_insane2"
                && !self.pupil_path.is_empty()
                && actor.greeting <= 0.
                && !actor.speaking
            {
                let clip = &self.models[actor.model].data.clips["walk"];
                ambient::advance(
                    actor,
                    dt,
                    world,
                    &self.pupil_path,
                    clip.distance / clip.duration(),
                );
            } else {
                actor.tick(dt, world, eye);
            }
        }
        feedback
    }
    pub fn loot_sources(&self) -> Vec<crate::games::alice::loot::Source> {
        if self.owns_pandemonium {
            return Vec::new();
        }
        self.actors
            .iter()
            .enumerate()
            .filter(|(_, a)| !self.registry_owns(a))
            .filter_map(|(id, a)| {
                if let Some(p) = &a.resident {
                    return p.active.then(|| crate::games::alice::loot::Source {
                        id,
                        feet: p.position(),
                        dead: p.health() <= 0.,
                        grade: p.grade(),
                    });
                }
                if let Some(p) = &a.clock {
                    return p.active.then_some(crate::games::alice::loot::Source {
                        id,
                        feet: p.feet,
                        dead: p.health <= 0.,
                        grade: crate::games::alice::loot::Grade::Large,
                    });
                }
                if let Some(p) = &a.imp {
                    return p.active.then_some(crate::games::alice::loot::Source {
                        id,
                        feet: p.feet,
                        dead: p.health <= 0.,
                        grade: crate::games::alice::loot::Grade::Small,
                    });
                }
                if let Some(p) = &a.chess {
                    return p.active.then_some(crate::games::alice::loot::Source {
                        id,
                        feet: p.feet,
                        dead: p.health <= 0.,
                        grade: p.kind.grade(),
                    });
                }
                if let Some(ant) = &a.ant {
                    return ant.enabled.then_some(crate::games::alice::loot::Source {
                        id,
                        feet: ant.feet,
                        dead: ant.health <= 0.,
                        grade: ant.grade(),
                    });
                }
                a.guard.as_ref().map(|g| crate::games::alice::loot::Source {
                    id,
                    feet: g.feet,
                    dead: g.health <= 0.,
                    grade: match a.spawn.model.as_str() {
                        "cardguard_heart" => crate::games::alice::loot::Grade::Large,
                        "cardguard_spade" | "cardguard_diamond" => crate::games::alice::loot::Grade::Medium,
                        _ => crate::games::alice::loot::Grade::Small,
                    },
                })
            })
            .collect()
    }
    pub fn targets(&self) -> Vec<combat::Target> {
        self.actors
            .iter()
            .enumerate()
            .filter_map(|(i, a)| {
                if self.owns_pandemonium || self.registry_owns(a) {
                    return None;
                }
                if let Some(ant) = &a.ant {
                    return (ant.enabled && ant.health > 0.).then(|| ant.target(i));
                }
                if let Some(p) = &a.resident {
                    return p.vulnerable().then(|| p.target(i));
                }
                if let Some(p) = &a.clock {
                    return (p.active && p.health > 0.).then(|| p.target(i));
                }
                if let Some(p) = &a.imp {
                    return (p.active && p.health > 0.).then(|| p.target(i));
                }
                if let Some(p) = &a.chess {
                    return (p.active && p.health > 0.).then(|| p.target(i));
                }
                a.guard
                    .as_ref()
                    .filter(|g| g.health > 0.)
                    .map(|g| g.target(i))
            })
            .collect()
    }
    /// Protected pupils are contact surfaces, never hostile/auto-aim targets.
    pub fn mallet_contacts(&self) -> Vec<combat::Target> {
        self.actors
            .iter()
            .enumerate()
            .filter_map(|(id, a)| {
                if !a.spawn.model.starts_with("c_insanechild")
                    || self.registry_owns(a)
                    || a.guide.as_ref().is_some_and(|g| !g.visible())
                    || self.scene_hidden.contains(&a.spawn.name)
                    || (a.spawn.hidden && !a.story_visible)
                {
                    return None;
                }
                let (min, max) = self.models[a.model].data.meta.bounds?;
                Some(combat::Target {
                    id,
                    center: a.position() + (min + max) * (0.5 * a.spawn.scale),
                    half: (max - min) * (0.5 * a.spawn.scale),
                })
            })
            .collect()
    }
    pub fn hit(&mut self, hit: combat::Hit) -> Option<(String, &'static str)> {
        let actor = self.actors.get_mut(hit.id)?;
        if let Some(p) = &mut actor.resident {
            return p.hit(hit).map(|s| {
                (
                    if p.health() <= 0. {
                        "Enemy defeated".into()
                    } else {
                        format!("Enemy hit / {:.0} health", p.health())
                    },
                    s,
                )
            });
        }
        if let Some(p) = &mut actor.clock {
            return p.hit(hit).map(|s| {
                (
                    if p.health == 0. {
                        "Clockwork Automaton defeated".into()
                    } else {
                        format!("Clockwork hit / {:.0} health", p.health)
                    },
                    s,
                )
            });
        }
        if let Some(p) = &mut actor.imp {
            let fork = self.models[actor.model].imp_fork(p);
            let old_health = p.health;
            let sound = p.hit(hit);
            if old_health > 0. && p.gibbed {
                if let Some(fork) = fork {
                    p.fork_origin(fork);
                }
            }
            return sound.map(|s| {
                (
                    if p.health == 0. {
                        "Fire Imp defeated".into()
                    } else {
                        format!("Fire Imp hit / {:.0} health", p.health)
                    },
                    s,
                )
            });
        }
        if let Some(p) = &mut actor.chess {
            let old = p.health;
            let sound = p.hit(hit)?;
            return Some((
                if p.health == 0. {
                    format!("{} defeated", p.kind.name())
                } else if old == p.health {
                    "Shield blocked the hit".into()
                } else {
                    format!("{} hit / {:.0} health", p.kind.name(), p.health)
                },
                sound,
            ));
        }
        if actor.spawn.model.starts_with("c_insanechild") {
            // Pupils retain their original protected health and zero knockback.
            // Direct contact still produces the shared electrocution shell.
            crate::games::alice::electric::hit(&mut actor.electric, hit);
            return None;
        }
        if let Some(ant) = &mut actor.ant {
            let sound = ant.hit(hit)?;
            return Some((
                if ant.health == 0. {
                    "Ant defeated".into()
                } else {
                    format!("Ant hit / {:.0} health", ant.health)
                },
                sound,
            ));
        }
        let guard = actor.guard.as_mut()?;
        let sound = guard.hit(hit)?;
        println!(
            "Club guard hit: {} damage, {} health",
            hit.damage, guard.health
        );
        Some((
            if guard.health == 0. {
                "Card guard defeated".into()
            } else {
                format!("Card guard hit / {:.0} health", guard.health)
            },
            sound,
        ))
    }
    pub fn reset_combat(&mut self) {
        for a in &mut self.actors {
            if a.guard.is_some() {
                a.guard = Some(Guard::new(a.spawn.origin, a.spawn.yaw, a.spawn.scale));
            }
        }
    }
    /// A binding must name a drawn, available actor; model friendliness alone never
    /// creates a conversation. Controller-owned actors provide their own drawn pose.
    pub fn talk_target(&self, name: &str, world: &World, eye: Vec3, aim: Vec3) -> Option<Vec3> {
        self.actors
            .iter()
            .find(|a| {
                a.spawn.name == name
                    && !self.owns_duchess
                    && !self.registry_owns(a)
                    && !self.scene_hidden.contains(name)
                    && (!a.spawn.hidden || a.story_visible)
                    && self.models[a.model].data.friendly
                    && a.can_greet(world, eye, aim)
            })
            .map(Actor::target)
    }
    pub fn begin_talk(&mut self, name: &str) {
        if let Some(actor) = self.actors.iter_mut().find(|a| a.spawn.name == name) {
            actor.greeting = 3.;
            actor.ending_talk = false;
            actor.cooldown = 4.;
            actor.time = 0.;
        }
        self.greetings += 1;
    }
    pub fn story_pose(&mut self, story: &crate::games::alice::story::Story, dt: f32, world: &World, eye: Vec3) {
        let cast = story.cast();
        let speaker = story.line().map(|l| l.actor.as_str());
        let targets: BTreeMap<_, _> = self
            .actors
            .iter()
            .map(|a| (a.spawn.name.clone(), a.target()))
            .collect();
        for actor in &mut self.actors {
            let target = story
                .line()
                .and_then(|l| l.watches.get(&actor.spawn.name))
                .and_then(|name| {
                    if crate::games::alice::story::speakers::is_alice(name) {
                        Some(eye)
                    } else {
                        targets.get(name).copied()
                    }
                });
            actor.watch.update(
                dt,
                target.map(|p| Quat::from_rotation_z(-actor.yaw) * (p - actor.target())),
            );
            actor.story_visible = cast.contains(&actor.spawn.name.as_str());
            // Advancing the last line must not immediately reopen the whole
            // conversation. Keep this existing saved cooldown armed throughout
            // automatic conversations too; gameplay time releases it afterward.
            if self.owns_village && actor.story_visible && self.models[actor.model].data.friendly {
                actor.cooldown = actor.cooldown.max(1.);
            }
            let speaking = speaker == Some(actor.spawn.name.as_str());
            if speaking != actor.speaking {
                actor.time = 0.;
                actor.ending_talk = !speaking;
                actor.greeting = 0.;
            }
            actor.speaking = speaking;
            actor.mouth = story.mouth(&[&actor.spawn.name]);
            // Normal NPC simulation pauses during dialogue; advance only the cast's
            // presentation with the same pause-aware clock as the subtitle.
            if actor.story_visible {
                actor.time += dt;
                actor.face(dt, world, eye, true);
            }
        }
    }
}
