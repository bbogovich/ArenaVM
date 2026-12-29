//! Drawing the running cast.
use super::*;

impl Npcs {
    pub fn draw(
        &mut self,
        camera: Vec3,
        direction: Vec3,
        atmosphere: &Atmosphere,
        fullbright: bool,
    ) {
        self.material.atmosphere(atmosphere, camera);
        self.material.bind();
        for (id, actor) in self.actors.iter().enumerate() {
            if actor.ant.as_ref().is_some_and(|a| !a.enabled) { continue; }
            if actor.guide.as_ref().is_some_and(|g| !g.visible()) {
                continue;
            }
            if self.scene_hidden.contains(&actor.spawn.name) {
                continue;
            }
            if self.registry_owns(actor) {
                continue;
            }
            if (self.owns_duchess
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
            if (actor.spawn.hidden
                || (self.owns_pandemonium
                    && matches!(actor.spawn.name.as_str(), "rope_cat" | "cards_cat")))
                && !actor.story_visible
            {
                continue;
            }
            if let Some(p) = &actor.resident {
                if let resident::Body::Card(g) = &p.body {
                    if p.active {
                        let art = self.card_art.entry(id).or_insert_with(|| {
                            card_art::Art::new(self.models[actor.model].own_effect.as_ref())
                        });
                        if let Some(props) = self.card_props.get_mut(&g.kind) {
                            art.shots(g, props, camera, atmosphere, fullbright, &self.material);
                        }
                    }
                }
                if let resident::Body::Wildlife(g) = &p.body {
                    if p.active {
                        self.wildlife_art
                            .entry(id)
                            .or_insert_with(|| wildlife_art::Art::new(&self.models[actor.model]))
                            .draw(g, &self.models[actor.model], camera, atmosphere, &self.attack_fx);
                    }
                }
                if let resident::Body::Magma(g) = &p.body {
                    if p.active {
                        self.magma_art
                            .entry(id)
                            .or_insert_with(|| {
                                magma_art::Art::new(self.models[actor.model].own_effect.as_ref())
                            })
                            .draw(
                                g,
                                &self.models[actor.model].data,
                                self.magma_fire.as_ref(),
                                camera,
                                atmosphere,
                            );
                    }
                }
                if let resident::Body::Insect(g) = &p.body {
                    if p.active {
                        self.burrow_art
                            .entry(id)
                            .or_insert_with(|| {
                                burrow_art::Art::new(self.models[actor.model].own_effect.as_ref())
                            })
                            .draw(g, &self.models[actor.model].data, camera, atmosphere);
                    }
                }
                if let resident::Body::Snark(g) = &p.body {
                    if p.active {
                        let art = self.snark_art.entry(id).or_insert_with(|| {
                            snark_art::Art::new(self.models[actor.model].own_effect.as_ref())
                        });
                        if let Some(props) = self.snark_props.get_mut(&g.kind) {
                            art.shots(g, props, camera, atmosphere, fullbright, &self.material);
                        }
                        art.tongue(g, &self.models[actor.model].data);
                    }
                }
                if let resident::Body::Plant(plant) = &p.body {
                    self.spores.retain(|(owner, serial), _| {
                        *owner != id || plant.shots.iter().any(|s| s.serial == *serial)
                    });
                    for shot in &plant.shots {
                        let transform = Transform {
                            translation: shot.position,
                            rotation: Quat::from_rotation_arc(Vec3::X, shot.direction),
                        };
                        if plant.kind == crate::games::alice::plants::Kind::Rose {
                            if let Some(prop) = &mut self.thorn {
                                self.material.bind();
                                prop.draw_frame(transform, 1., fullbright, shot.age, true);
                            }
                        } else if let Some(template) = &self.spore {
                            let effect = self
                                .spores
                                .entry((id, shot.serial))
                                .or_insert_with(|| template.fork());
                            effect.draw(
                                shot.age,
                                1.,
                                |at, _| Transform {
                                    translation: shot.position
                                        - shot.direction * 600. * (shot.age - at),
                                    ..transform
                                },
                                |_, _, default| default,
                                camera,
                                atmosphere,
                            );
                        }
                    }
                }
                p.effects(&mut self.acorn, &mut self.resident_diamond, fullbright);
                self.material.bind();
            }
            if let (Some(p), Some(prop)) = (&actor.clock, &mut self.clock_prop) {
                let art = self.clock_art.entry(id).or_insert_with(|| {
                    clock_art::Art::new(
                        self.models[actor.model].own_effect.as_ref(),
                        self.clock_trail.as_ref(),
                    )
                });
                art.shots(p, prop, camera, atmosphere, fullbright, &self.material);
            }
            if let (Some(ant), Some(props)) = (&actor.ant, &mut self.ant_shots) {
                for shot in &ant.shots {
                    crate::games::alice::ant::draw_shot(props, shot, fullbright);
                }
                crate::games::alice::ant::draw_blasts(ant);
                self.material.bind();
            }
            if let Some(p) = &actor.imp {
                if let Some(parts) = &p.fragments {
                    self.material.bind();
                    for (prop, part) in self.imp_debris.iter_mut().zip(parts) {
                        prop.draw(
                            Transform {
                                translation: part.position,
                                rotation: part.rotation,
                            },
                            p.scale * (5. - p.time).clamp(0., 1.),
                            fullbright,
                        );
                    }
                }
            }
            if let Some(beam) = actor.chess.as_ref().and_then(|p| p.beam.as_ref()) {
                self.attack_fx.lightning(beam.from, beam.to, camera, beam.age, 500., true, atmosphere);
                self.material.bind();
            }
            let offset = actor.target() - camera;
            if offset.length_squared() > 3500. * 3500.
                || (offset.length_squared() > 200. * 200.
                    && offset.normalize().dot(direction) < -0.3)
            {
                continue;
            }
            let model = &mut self.models[actor.model];
            if let Some(p) = &actor.resident {
                p.draw(model, fullbright, &self.material);
                if p.active {
                    if let resident::Body::Snark(g) = &p.body {
                        if let Some(art) = self.snark_art.get_mut(&id) {
                            art.smoke(g, &model.data, camera, atmosphere);
                        }
                    }
                }
                if p.active {
                    if let resident::Body::Card(g) = &p.body {
                        if let Some(art) = self.card_art.get_mut(&id) {
                            art.charge(g, &model.data, camera, atmosphere);
                        }
                    }
                }
                self.material.bind();
                continue;
            }
            if let Some(p) = &actor.clock {
                model.draw_clock(p, fullbright, &self.material);
                if let Some(art) = self.clock_art.get_mut(&id) {
                    art.steam(p, &model.data, camera, atmosphere);
                }
                self.material.bind();
                continue;
            }
            if let Some(p) = &actor.imp {
                model.draw_imp(p, fullbright, &self.material);
                continue;
            }
            if let Some(piece) = &actor.chess {
                model.draw_chess(piece, fullbright, &self.material);
                continue;
            }
            if let Some(ant) = &actor.ant {
                model.draw_ant(ant, fullbright, &self.material);
                continue;
            }
            if let Some(guard) = &actor.guard {
                model.draw_guard(guard, fullbright, camera, atmosphere, &self.material);
                continue;
            }
            let d = &model.data;
            let idle = actor
                .spawn
                .animation
                .as_ref()
                .filter(|n| d.clips.contains_key(*n))
                .unwrap_or(&d.idle);
            let idle = if let Some(g) = &actor.guide {
                g.clip()
            } else if actor.walk.is_some() {
                "walk"
            } else {
                idle
            };
            let (mut local, clip, at, looping) = d.performance(
                idle,
                actor.greeting > 0. || actor.speaking,
                actor.ending_talk,
                actor.time,
            );
            actor.watch.apply(&d.skeleton, &mut local);
            let animation = &d.clips[&clip];
            let visual = d.events.visual(
                &clip,
                at,
                animation.duration(),
                animation.frame_time,
                looping,
            );
            let transform = Transform {
                translation: actor.position(),
                rotation: Quat::from_rotation_z(actor.yaw),
            };
            model.draw_pose(
                &local,
                actor.mouth,
                actor.time,
                true,
                transform,
                actor.spawn.scale,
                fullbright,
                true,
                &visual,
                None,
            );
            model.draw_effects(
                &clip,
                at,
                looping,
                transform,
                actor.spawn.scale,
                camera,
                atmosphere,
            );
            model.draw_electric(actor.electric);
            self.material.bind();
        }
        gl_use_default_material();
    }
}
