//! A model's definition, clips and script metadata, read from the game's assets.
use super::*;

#[derive(Default)]
pub(super) struct Metadata {
    pub(super) hidden: BTreeSet<String>,
    pub(super) attachments: Vec<(String, String, f32)>,
    pub(super) friendly: bool,
    pub(super) name: String,
    pub(super) bounds: Option<(Vec3, Vec3)>,
    pub(super) airborne: bool,
}
/// Read only the init/server declaration, excluding comments, client effects and animation events.
pub(super) fn metadata(text: &str) -> Result<Metadata> {
    let tokens = bsp::tokens(text)?;
    let mut result = Metadata::default();
    let Some(start) = tokens.iter().position(|t| t.eq_ignore_ascii_case("init")) else {
        return Ok(result);
    };
    let mut depth = 0;
    let mut server = false;
    for i in start + 1..tokens.len() {
        match tokens[i].as_str() {
            "{" => depth += 1,
            "}" => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                if depth == 1 {
                    server = false;
                }
            }
            _ if depth == 1 && tokens[i].eq_ignore_ascii_case("server") => server = true,
            _ if depth == 2 && server => {
                let args = &tokens[i..];
                match args[0].to_lowercase().as_str() {
                    "fly" | "swim" => result.airborne = true,
                    "gravity" if args.get(1).is_some_and(|v| v.parse::<f32>() == Ok(0.)) => {
                        result.airborne = true;
                    }
                    "setsize" if args.len() >= 3 => {
                        if let (Some(min), Some(max)) = (vector(&args[1]), vector(&args[2])) {
                            if min.cmplt(max).all() && (max - min).max_element() < 4096. {
                                result.bounds = Some((min, max));
                            }
                        }
                    }
                    "friend" | "civilian" => result.friendly = true,
                    "name" if args.len() >= 2 => result.name = args[1].clone(),
                    "surface" if args.len() >= 3 && args[2] == "+nodraw" => {
                        result.hidden.insert(args[1].to_lowercase());
                    }
                    "attachmodel" if args.len() >= 4 => {
                        if let (Some(model), Ok(scale)) =
                            (model_name(&args[1]), args[3].parse::<f32>())
                        {
                            if (0.01..=10.).contains(&scale) && result.attachments.len() < 8 {
                                result.attachments.push((model, args[2].clone(), scale));
                            }
                        }
                    }
                    _ => (),
                }
            }
            _ => (),
        }
    }
    Ok(result)
}
pub(super) struct Data {
    pub(super) card_cut: Option<crate::games::alice::dismember::Recipe>,
    pub(super) card_muzzle: Option<(usize, Vec3)>,
    pub(super) ladybug_timing: Option<crate::games::alice::ladybug::Timing>,
    pub(super) events: crate::animation_events::Model,
    pub(super) def: Definition,
    pub(super) meta: Metadata,
    pub(super) skeleton: Skeleton,
    pub(super) clips: BTreeMap<String, Animation>,
    pub(super) idle: String,
    pub(super) greeting: String,
    pub(super) idle_variants: Vec<String>,
    pub(super) talk_variants: Vec<String>,
    pub(super) friendly: bool,
    pub(super) combat: Option<Timing>,
    /// Attachment tag bones whose stored rotations were renormalised on load.
    pub(super) off_norm_tags: BTreeSet<String>,
}
/// Models whose animations store non-unit packed rotations on unskinned
/// attachment tag bones: `(model, tag bones, reason)`. The tag list names every
/// bone observed across the model's clips; which of them a run meets depends on
/// the clips it loads. `check` fails for any other model that needs the
/// tolerance, for a tag missing from its entry, and for an entry that no loaded
/// clip needs any more, so this list cannot drift from the data. Skinned bones
/// are never listed.
pub(super) const OFF_NORM_TAGS: &[(&str, &[&str], &str)] = &[(
    "c_clockwork",
    &["tag_left_hand", "tag_right_hand"],
    "authored hand tags are stored at a reduced length (squared length about 0.60 to 0.75); they skin nothing and are renormalised on load",
)];
impl Data {
    pub(super) fn load(assets: &mut Assets, name: &str, extra: &[String]) -> Result<Self> {
        let path = format!("models/{name}.tik");
        let def = Definition::load(assets, &path)?;
        ensure!(!def.model.is_empty(), "NPC requires a skeleton: {name}");
        let meta = metadata(&String::from_utf8_lossy(&assets.read(&path)?))?;
        let skeleton = Skeleton::parse(&assets.read(&format!("{}/{}", def.path, def.model))?)?;
        let idle = [
            "idle",
            "idle1",
            "idle01",
            "stand_idle1",
            "sit_idle1",
            "fly",
            "stand",
            "stand_base",
            "ready",
            "insidethrone",
        ]
        .into_iter()
        .find(|n| def.animations.get(*n).is_some_and(|n| n.ends_with(".ska")))
        .map(str::to_owned)
        .or_else(|| {
            def.animations
                .iter()
                .find(|(n, f)| n.starts_with("idle") && f.ends_with(".ska"))
                .map(|(n, _)| n.clone())
        })
        .with_context(|| format!("NPC {name} has no supported idle clip"))?;
        let greeting = [
            "talk",
            "talk1",
            "talk01",
            "sit_talk1",
            "stand_talk1",
            "idle2",
            "idle02",
            "stand_idle2",
        ]
        .into_iter()
        .find(|n| def.animations.contains_key(*n))
        .unwrap_or(&idle)
        .to_owned();
        let mut names: BTreeSet<String> = extra
            .iter()
            .filter(|n| def.animations.contains_key(*n))
            .cloned()
            .collect();
        names.extend([idle.clone(), greeting.clone()]);
        let mut idle_variants = family(&def, &idle);
        if name.starts_with("c_torchgnome") {
            idle_variants.extend(
                ["twitch1", "twitch2"]
                    .into_iter()
                    .filter(|n| def.animations.contains_key(*n))
                    .map(str::to_owned),
            );
        }
        let talk_variants = family(&def, &greeting);
        names.extend(idle_variants.iter().chain(&talk_variants).cloned());
        names.extend(
            ["talkbegin", "talkend"]
                .into_iter()
                .filter(|n| def.animations.contains_key(*n))
                .map(str::to_owned),
        );
        if crate::games::alice::ant::is_ant(name) {
            names.extend(
                if name == "c_armyantcorp" {
                    crate::games::alice::ant::CORPORAL
                } else {
                    crate::games::alice::ant::REGULAR
                }
                .iter()
                .map(|s| s.to_string()),
            );
        }
        if name == "cardguard_diamond" {
            names.extend(resident::DIAMOND_CLIPS.iter().map(|s| s.to_string()));
        }
        if let Some(kind) = crate::games::alice::cards::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
        }
        if let Some(kind) = crate::games::alice::wildlife::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
        }
        if name == crate::games::alice::magma::MODEL {
            names.extend(crate::games::alice::magma::CLIPS.iter().map(|s| s.to_string()));
        }
        if let Some(kind) = crate::games::alice::burrow::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
        }
        if let Some(kind) = crate::games::alice::snark::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
            ensure!(
                skeleton.bones.iter().any(|b| b.name == "tag_mouth"),
                "Snark mouth missing"
            );
        }
        if let Some(kind) = crate::games::alice::plants::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
            ensure!(
                skeleton.bones.iter().any(|b| b.name == kind.tag()),
                "Plant attachment missing"
            );
        }
        if name == "c_boojum" {
            names.extend(resident::BOOJUM_CLIPS.iter().map(|s| s.to_string()));
        }
        if name == "c_ladybug" {
            names.extend(crate::games::alice::ladybug::CLIPS.iter().map(|s| s.to_string()));
        }
        if name == crate::games::alice::clockwork::MODEL {
            for tag in [
                "tag_left_hand",
                "tag_right_hand",
                "tag_steam",
                "tag_steam01",
            ] {
                ensure!(
                    skeleton.bones.iter().any(|b| b.name == tag),
                    "Clockwork attachment missing: {tag}"
                );
            }
            names.extend(crate::games::alice::clockwork::CLIPS.iter().map(|s| s.to_string()));
        }
        if name == crate::games::alice::fire_imp::MODEL {
            names.extend(crate::games::alice::fire_imp::CLIPS.iter().map(|s| s.to_string()));
        }
        if let Some(kind) = crate::games::alice::chess::Kind::from_model(name) {
            names.extend(kind.clips().iter().map(|s| s.to_string()));
        }
        if name == "cardguard_club" {
            names.extend(
                [
                    "walk",
                    "alert1",
                    "attack1",
                    "pain1",
                    "death_1",
                    "death_3a",
                    "death_3b",
                    "death_3c",
                    "death_top",
                ]
                .map(str::to_owned),
            );
        }
        if def.animations.contains_key("death_frozen") {
            names.insert("death_frozen".into());
        }
        let mut clips = BTreeMap::new();
        let tags = skeleton.unskinned_tags();
        let mut off_norm_tags = BTreeSet::new();
        for n in names {
            let file = def
                .animations
                .get(&n)
                .with_context(|| format!("Missing {name} animation {n}"))?;
            if file.ends_with(".ska") {
                let (clip, repaired) =
                    Animation::parse_tags(&assets.read(&format!("{}/{file}", def.path))?, &tags)?;
                off_norm_tags.extend(repaired.into_iter().map(|b| skeleton.bones[b].name.clone()));
                clips.insert(n, clip);
            }
        }
        let friendly = meta.friendly
            || [
                "c_cheshire",
                "c_gnomeold",
                "c_whiterabbit",
                "c_mockturtle",
                "c_gryphon",
                "c_caterpillar",
                "c_bill",
                "c_humptydumpty",
                "c_dormouse",
                "c_marchhare",
            ]
            .contains(&name)
            || name.starts_with("c_torchgnome");
        let sever = if name == "cardguard_club" {
            Some(crate::games::alice::dismember::club_recipes(assets)?)
        } else {
            None
        };
        let combat = (name == "cardguard_club").then(|| Timing {
            sever,
            alert: clips["alert1"].duration(),
            attack: clips["attack1"].duration(),
            hit: clips["attack1"].frame_time * 14.,
            pain: clips["pain1"].duration(),
            death: clips["death_1"].duration(),
        });
        let card_muzzle = if name == "cardguard_spade" {
            let (staff, model) = crate::games::alice::weapons::read_model(assets, "w_spadestaff")?;
            let bone = skeleton
                .bones
                .iter()
                .position(|b| b.name == "tag_weapon")
                .context("Spade staff attachment missing")?;
            let point = model
                .tags
                .get("tag_barrel")
                .and_then(|v| v.first())
                .context("Spade staff muzzle missing")?;
            Some((bone, *point * staff.scale))
        } else {
            None
        };
        if name == "cardguard_heart" {
            ensure!(
                skeleton.bones.iter().any(|b| b.name == "tag_barrel"),
                "Heart muzzle missing"
            );
        }
        Ok(Self {
            card_muzzle,
            card_cut: if name == "cardguard_spade" {
                Some(crate::games::alice::dismember::card::recipe(assets)?)
            } else {
                None
            },
            ladybug_timing: if name == "c_ladybug" {
                Some(crate::games::alice::ladybug::Timing::load(assets)?)
            } else {
                None
            },
            events: crate::animation_events::Model::load(assets, &path)?,
            def,
            meta,
            skeleton,
            clips,
            idle,
            greeting,
            idle_variants,
            talk_variants,
            friendly,
            combat,
            off_norm_tags,
        })
    }
    pub(super) fn performance(
        &self,
        idle: &str,
        speaking: bool,
        ending: bool,
        time: f32,
    ) -> (Vec<Transform>, String, f32, bool) {
        let mut time = time;
        let transition = if speaking { "talkbegin" } else { "talkend" };
        if (speaking || ending) && self.clips.contains_key(transition) {
            let clip = &self.clips[transition];
            if time < clip.duration() {
                return (clip.sample(time, false), transition.into(), time, false);
            }
            time -= clip.duration();
        }
        let base = if speaking { &self.greeting } else { idle };
        let variants = if speaking {
            &self.talk_variants
        } else {
            &self.idle_variants
        };
        if !speaking && idle != self.idle {
            return (self.clips[idle].sample(time, true), idle.into(), time, true);
        }
        let mut sequence = vec![(
            base,
            if speaking {
                self.clips[base].duration()
            } else {
                // Retain complete idle cycles before a fidget, preserving its rest pose.
                self.clips[base].duration() * (14. / self.clips[base].duration()).ceil().max(1.)
            },
        )];
        sequence.extend(
            variants
                .iter()
                .filter(|n| n.as_str() != base)
                .map(|n| (n.as_str(), self.clips[n].duration())),
        );
        let total: f32 = sequence.iter().map(|(_, duration)| duration).sum();
        time = time.rem_euclid(total);
        for (i, (name, duration)) in sequence.iter().enumerate() {
            if time < *duration {
                let mut pose = self.clips[*name].sample(time, true);
                if sequence.len() > 1 && time < 0.12 {
                    let previous = sequence[(i + sequence.len() - 1) % sequence.len()].0;
                    let previous = &self.clips[previous];
                    for (p, old) in pose
                        .iter_mut()
                        .zip(previous.sample(previous.duration(), false))
                    {
                        *p = old.blend(*p, time / 0.12);
                    }
                }
                return (pose, (*name).into(), time, true);
            }
            time -= duration;
        }
        (self.clips[base].sample(0., true), base.to_owned(), 0., true)
    }
}
// Only numbered variants of the same posture: never mix seated and standing acts,
// or turn a script-specific gesture (such as talk_goaway) into a generic greeting.
pub(super) fn family(def: &Definition, base: &str) -> Vec<String> {
    let numbered = def
        .animations
        .iter()
        .find(|(name, file)| {
            def.animations.get(base) == Some(*file) && name.ends_with(|c: char| c.is_ascii_digit())
        })
        .map(|(name, _)| name.as_str())
        .unwrap_or(base);
    let prefix = numbered.trim_end_matches(|c: char| c.is_ascii_digit());
    def.animations
        .iter()
        .filter(|(name, file)| {
            file.ends_with(".ska")
                && name.strip_prefix(prefix).is_some_and(|tail| {
                    !tail.is_empty() && tail.chars().all(|c| c.is_ascii_digit())
                })
        })
        .map(|(name, _)| name.clone())
        .collect()
}
