//! What becomes of the dead: dissolved by the shot that killed them, or left lying a while and then
//! taken away as their kind goes (read from gamex86.dll).
use super::world::{Ent, World};
use crate::assets::Assets;
use macroquad::prelude::Vec3;

/// The dissolving a killing shot started, until it is shown; when the body is disposed of; and when
/// what is left of it goes. Entity keys, so saves keep them.
const DISSOLVE: &str = "remains_dissolve";
const REST_UNTIL: &str = "remains_rest";
const GONE_AT: &str = "remains_gone";

/// How long a body lies once its death clip is over, and how long its dissolving is given.
const RESTS: f32 = 5.;
const DISSOLVES: f32 = 5.;
/// `fadeout` takes 0.03 of what shows off each of the game's 20 frames a second.
const FADES: f32 = 1. / 0.03 / 20.;
/// `deathsink`: how far down and how long (assumed).
const SINKS: (f32, f32) = (48., 3.);

impl World {
    /// A character was killed by harm of this kind.
    pub(super) fn slain(&mut self, id: usize, means: &str) {
        let e = &mut self.ents[id];
        let spared = e.actor.as_ref().is_none_or(|a| !a.rig.is_actor() || a.flag("cannotdisintegrate"));
        if let Some(effect) = self.rules.dissolving.and_then(|effect| effect(means)).filter(|_| !spared) {
            e.keys.insert(DISSOLVE.into(), effect.into());
        }
    }
}

/// Its death clip, `length` long, has begun: dissolve it, or say how long it is to lie. The game
/// starts counting when the body settles (`deadbody`, `0x100d6a40`); here, when the clip is over
/// (assumed). Half a second does for some there, by a field not made out (`+0x9b8`).
pub(super) fn begin(world: &mut World, assets: &mut Assets, id: usize, length: f32) {
    let now = world.time;
    if let Some(effect) = world.ents[id].keys.remove(DISSOLVE) {
        super::fx::display_effect(world, assets, id, &effect, "");
        world.ents[id].keys.insert(GONE_AT.into(), (now + DISSOLVES).to_string());
    } else if world.ents[id].actor.as_ref().is_some_and(|a| a.rig.is_actor()) {
        world.ents[id].keys.insert(REST_UNTIL.into(), (now + length + RESTS).to_string());
    }
}

/// Dispose of the bodies that have lain long enough (`actorfade`, gamex86.dll `0x100dceac`): faded,
/// sunk, or gone with their kind's effect. One told none of these stays.
pub(super) fn tick(world: &mut World, assets: &mut Assets) {
    let now = world.time;
    let due = |e: &Ent, key: &str| e.key(key).and_then(|t| t.parse::<f32>().ok()).is_some_and(|t| t <= now);
    for id in 0..world.ents.len() {
        let e = &mut world.ents[id];
        let Some(actor) = e.actor.as_ref().filter(|a| a.health <= 0. && !e.removed) else { continue };
        if due(e, GONE_AT) {
            e.removed = true;
            continue;
        }
        if !due(e, REST_UNTIL) {
            continue;
        }
        // Asked of the definition now, so bodies in older saves go too.
        let told = |name: &str| actor.rig.server.iter().rev().find(|(command, _)| command == name).map(|(_, args)| args.first().cloned().unwrap_or_default());
        let (fades, sinks, effect) = (told("deathfade").is_some(), told("deathsink").is_some(), told("deatheffect").unwrap_or_default());
        e.keys.remove(REST_UNTIL);
        let lasts = if fades {
            e.alpha_fade = Some((e.alpha.unwrap_or(1.), 0., now, FADES));
            FADES
        } else if sinks {
            e.move_time = SINKS.1;
            e.pending = Some((Vec3::Z * -SINKS.0, Vec3::ZERO));
            SINKS.1
        } else if !effect.is_empty() {
            super::fx::display_effect(world, assets, id, &effect, "");
            DISSOLVES
        } else {
            continue;
        };
        world.ents[id].keys.insert(GONE_AT.into(), (now + lasts).to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::actors::{rig::Rig, Actor};
    use std::rc::Rc;

    fn body(flags: &[&str], told: &[(&str, &str)]) -> (World, Assets, usize) {
        let mut world = World::default();
        world.gameplay = Rc::new(crate::arena::gameplay::Gameplay::parse(
            "OBJECT FadeOutPhaser DisplayEffects\n{\n string ShaderName phaser_death\n float EffectTime 1.5\n float FadeTime 2\n}\nOBJECT TransportOutLurker DisplayEffects\n{\n string ShaderName fadeout-lurker\n float EffectTime 3\n float TransportTime 2\n}\n",
        ));
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let mut rig = Rig::fixture(&[("idle", 1), ("death", 4)]);
        rig.classname = "actor".into();
        rig.server = told.iter().map(|(command, arg)| (command.to_string(), vec![arg.to_string()])).collect();
        let mut actor = Actor::new(Rc::new(rig), 1.);
        (actor.health, actor.max_health) = (10., 10.);
        flags.iter().for_each(|f| actor.set_flag(f, true));
        let id = world.add_named(Ent { class: "actor".into(), actor: Some(Box::new(actor)), ..Default::default() });
        (world, Assets::fixture(), id)
    }

    /// Kinds beginning "vaporize" dissolve.
    const DISSOLVES: crate::games::Rules = crate::games::Rules { dissolving: Some(|means| means.starts_with("vaporize").then_some("FadeOutPhaser")), ..crate::games::Rules::NONE };

    #[test]
    fn a_game_with_no_rule_for_it_dissolves_nobody() {
        let (mut w, _, id) = body(&[], &[]);
        w.rules = &crate::games::Rules::NONE;
        w.hurt_at(id, 50., Some(0), "vaporize", None);
        assert!(w.ents[id].key(DISSOLVE).is_none());
    }

    #[test]
    fn a_vaporizing_shot_dissolves_whom_it_kills() {
        for (means, flags, goes) in [("vaporize_comp", &[][..], true), ("phaser", &[][..], false), ("vaporize", &["cannotdisintegrate"][..], false)] {
            let (mut w, mut assets, id) = body(flags, &[]);
            w.rules = &DISSOLVES;
            w.hurt_at(id, 5., Some(0), means, None);
            assert!(w.ents[id].key(DISSOLVE).is_none(), "it only hurt");
            w.hurt_at(id, 50., Some(0), means, None);
            begin(&mut w, &mut assets, id, 1.);
            assert_eq!(w.ents[id].beam.as_ref().is_some_and(|b| b.shader == "phaser_death"), goes, "{means}");
            // The spread first, then the fade.
            assert_eq!(w.ents[id].alpha_fade, goes.then_some((1., 0., 1.5, 2.)));
            w.time = 5.1;
            tick(&mut w, &mut assets);
            assert_eq!(w.ents[id].removed, goes);
        }
    }

    #[test]
    fn a_body_lies_a_while_then_goes_as_its_kind_does() {
        let (mut w, mut assets, id) = body(&[], &[("deatheffect", "TransportOut-Lurker")]);
        w.hurt_at(id, 50., Some(0), "bullet", None);
        begin(&mut w, &mut assets, id, 1.);
        let mut at = |t: f32| {
            w.time = t;
            tick(&mut w, &mut assets);
            (w.ents[id].beam.is_some(), w.ents[id].removed)
        };
        assert_eq!([5.9, 6.1, 11., 11.2].map(&mut at), [(false, false), (true, false), (true, false), (true, true)]);

        let (mut w, mut assets, id) = body(&[], &[("deathfade", "")]);
        w.hurt_at(id, 50., Some(0), "bullet", None);
        begin(&mut w, &mut assets, id, 0.);
        w.time = 5.;
        tick(&mut w, &mut assets);
        assert_eq!(w.ents[id].alpha_fade, Some((1., 0., 5., FADES)));

        let (mut w, mut assets, id) = body(&[], &[]);
        w.hurt_at(id, 50., Some(0), "bullet", None);
        begin(&mut w, &mut assets, id, 0.);
        w.time = 60.;
        tick(&mut w, &mut assets);
        assert!(!w.ents[id].removed, "nothing says how it goes");
    }
}
