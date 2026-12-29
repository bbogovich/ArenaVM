//! Loading a map's cast.
use super::*;

impl Npcs {
    pub fn load(
        assets: &mut Assets,
        map: &Bsp,
        name: &str,
        entry: Option<&str>,
        preview: bool,
        combat_preview: bool,
    ) -> Result<Self> {
        let spawns = if combat_preview && name == "skool1" && entry.is_none() {
            vec![Spawn {
                resident_spawn: None,
                clock_spawn: None,
                imp_spawn: None,
                chess_spawn: None,
                difficulty_variant: false,
                name: String::new(),
                hidden: false,
                model: "cardguard_club".into(),
                origin: vec3(-1888., 2040., -504.),
                yaw: -std::f32::consts::FRAC_PI_2,
                scale: 1.,
                animation: None,
            }]
        } else {
            placements(map, name, entry, preview)
        };
        let specs = texture::read_materials(assets)?;
        let mut models = Vec::new();
        let mut indices = BTreeMap::new();
        let unique: BTreeSet<_> = spawns.iter().map(|s| &s.model).collect();
        for model in unique {
            let mut extra = spawns
                .iter()
                .filter(|s| &s.model == model)
                .filter_map(|s| s.animation.clone())
                .collect::<Vec<_>>();
            if matches!(
                (name, model.as_str()),
                ("hedge1", "c_insanechild_muzzle" | "c_insanechild_chase")
                    | ("funhouse", "c_insanechild-runner")
            ) {
                extra.extend(["idle", "walk", "run_panic"].map(str::to_string));
                if model == "c_insanechild_muzzle" {
                    extra.push("idle01".into());
                }
            }
            if model == "c_insanechild_muzzle" && name == "skool1" {
                extra.push("walk".into());
            }
            match Model::load(assets, model, &extra, &specs) {
                Ok(data) => {
                    indices.insert(model.clone(), models.len());
                    models.push(data);
                }
                Err(e) => eprintln!("NPC deferred {model}: {e:#}"),
            }
        }
        let mut residents = BTreeMap::new();
        if !preview {
            for (id, spawn) in spawns.iter().enumerate() {
                if !spawn.hidden
                    && !resident::legacy(name, &spawn.model)
                    && !crate::games::alice::levels::serving(name, entry)
                        .any(|r| (r.owns_npc)(&spawn.name, &spawn.model))
                {
                    if let Some(p) = resident::Resident::new(spawn, map, name)? {
                        residents.insert(id, p);
                    }
                }
            }
        }
        let mut actors = spawns
            .into_iter()
            .enumerate()
            .filter_map(|(i, s)| {
                indices.get(&s.model).map(|&model| Actor {
                    resident: residents.remove(&i),
                    walk: None,
                    guide: if preview {
                        None
                    } else {
                        companions::State::new(name, &s)
                    },
                    watch: Default::default(),
                    story_visible: false,
                    speaking: false,
                    ending_talk: false,
                    mouth: 0.,
                    model,
                    clock: (s.model == crate::games::alice::clockwork::MODEL
                        && !preview
                        && !s.hidden
                        && !crate::games::alice::levels::serving(name, entry)
                            .any(|r| (r.owns_npc)(&s.name, &s.model)))
                    .then(|| {
                        crate::games::alice::clockwork::Automaton::new(
                            s.origin,
                            s.yaw,
                            s.scale,
                            i,
                            s.clock_spawn.is_none(),
                        )
                    }),
                    imp: (s.model == crate::games::alice::fire_imp::MODEL
                        && !preview
                        && !s.hidden
                        && !crate::games::alice::levels::serving(name, entry)
                            .any(|r| (r.owns_npc)(&s.name, &s.model)))
                    .then(|| {
                        let mut imp = crate::games::alice::fire_imp::Imp::new(
                            s.origin,
                            s.yaw,
                            s.scale,
                            i,
                            s.imp_spawn.is_none(),
                        );
                        imp.launch = imp_spawns::launch(map, name, &s);
                        imp
                    }),
                    chess: crate::games::alice::chess::Kind::from_model(&s.model)
                        .filter(|_| {
                            !(preview
                                || s.hidden
                                || crate::games::alice::levels::serving(name, entry)
                                    .any(|r| (r.owns_npc)(&s.name, &s.model)))
                        })
                        .map(|kind| {
                            let mut p = crate::games::alice::chess::Piece::new(kind, s.origin, s.yaw, s.scale, i);
                            p.script_wait = crate::games::alice::chess::script_wait(name, &s.name);
                            p.active = s.chess_spawn.is_none()
                                && !(name == "rchess1" && s.name.starts_with("king_"));
                            p
                        }),
                    ant: (crate::games::alice::ant::is_ant(&s.model)
                        && !(preview
                            || s.hidden
                            || (name == "potears1" && crate::games::alice::pool::cinema::owns(&s.name))
                            || crate::games::alice::levels::serving(name, entry)
                                .any(|r| (r.owns_npc)(&s.name, &s.model))))
                    .then(|| {
                        let mut a =
                            crate::games::alice::ant::Ant::new(i, s.model == "c_armyantcorp", s.origin, s.yaw);
                        a.scale = s.scale;
                        a.script_wait = crate::games::alice::ant::script_wait(name, &s.name);
                        a
                    }),
                    guard: (models[model].data.combat.is_some() && !preview)
                        .then(|| Guard::new(s.origin, s.yaw, s.scale)),
                    yaw: s.yaw,
                    spawn: s,
                    time: i as f32 * 0.31,
                    greeting: 0.,
                    cooldown: 0.,
                    footing: None,
                    falling: 0.,
                    electric: 0.,
                })
            })
            .collect::<Vec<_>>();
        println!(
            "NPCs: {} placed actors, {} models; club guard combat enabled outside peaceful preview",
            actors.len(),
            models.len()
        );
        let garden = garden::Logic::load(map,name,&mut actors)?;
        Ok(Self {
            attack_fx: attack_fx::Art::load(assets, &specs)?,
            garden,
            resident_diamond: if actors.iter().any(|a| {
                a.resident
                    .as_ref()
                    .is_some_and(|p| p.model() == "cardguard_diamond")
            }) {
                Some(Prop::load_animation(assets, "prj_diamond", "idle", &specs)?)
            } else {
                None
            },
            thorn: if actors.iter().any(|a| a.spawn.model == "c_bloodrose") {
                Some(Prop::load_animation(assets, "prj_thorn", "idle", &specs)?)
            } else {
                None
            },
            spore: if actors.iter().any(|a| a.spawn.model == "c_evilmushroom") {
                crate::particles::Attached::load(assets, "prj_spore2", &specs)?
            } else {
                None
            },
            spores: BTreeMap::new(),
            resident_ambushes: resident_spawns::ambushes(map, name)?,
            actor_world: (name == "grounds2").then(|| World::actor_world(map)).transpose()?,
            resident_initial: actors.iter().map(|a| a.resident.clone()).collect(),
            acorn: if actors.iter().any(|a| {
                a.resident
                    .as_ref()
                    .is_some_and(|p| p.model() == "c_ladybug")
            }) {
                Some(Prop::load_animation(assets, "prj_acorn", "acorn", &specs)?)
            } else {
                None
            },
            chess_ambushes: chess_spawns::ambushes(map, name)?,
            imp_ambushes: imp_spawns::ambushes(map, name)?,
            clock_ambushes: clock_spawns::ambushes(map, name)?,
            card_art: BTreeMap::new(),
            snark_art: BTreeMap::new(),
            burrow_art: BTreeMap::new(),
            magma_art: BTreeMap::new(),
            wildlife_art: BTreeMap::new(),
            magma_fire: if actors.iter().any(|a| a.spawn.model == crate::games::alice::magma::MODEL) {
                crate::particles::Attached::load(assets, "prj_fireball", &specs)?
            } else {
                None
            },
            snark_props: snark_art::Projectiles::load(assets, &actors, &specs)?,
            card_props: card_art::Projectiles::load(assets, &actors, &specs)?,
            clock_art: BTreeMap::new(),
            clock_prop: if actors.iter().any(|a| a.clock.is_some()) {
                Some(Prop::load(assets, "prj_hand", &specs)?)
            } else {
                None
            },
            clock_trail: if actors.iter().any(|a| a.clock.is_some()) {
                crate::particles::Attached::load(assets, "prj_hand", &specs)?
            } else {
                None
            },
            imp_debris: if actors.iter().any(|a| a.imp.is_some()) {
                [
                    "gb_meatbone1",
                    "gb_meatbone2",
                    "gb_meatbone3",
                    "gb_ribs",
                    "w_fork",
                ]
                .iter()
                .map(|n| Prop::load(assets, n, &specs))
                .collect::<Result<_>>()?
            } else {
                Vec::new()
            },
            pupil_path: ambient::path(map, name, entry)?,
            companion_routes: companions::Routes::load(map, name)?,
            scene_hidden: BTreeSet::new(),
            owns_village: name == "gvillage",
            owns_duchess: name == "potears3",
            owns_ladybugs: name == "potears1",
            owns_pandemonium: name == "pandemonium",
            owns_school_first: name == "skool1" && entry != Some("skool1_start2"),
            owns_school2: name == "skool2",
            levels: crate::games::alice::levels::serving(name, entry).collect(),
            ant_shots: if actors.iter().any(|a| a.ant.is_some()) {
                Some([
                    crate::games::alice::weapons::Prop::load_animation(assets, "prj_bullet", "idle", &specs)?,
                    crate::games::alice::weapons::Prop::load_animation(assets, "prj_grenade", "idle", &specs)?,
                ])
            } else {
                None
            },
            models,
            actors,
            material: crate::games::alice::character::skin_material()?,
            greetings: 0,
        })
    }
}
