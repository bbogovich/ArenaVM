//! For whoever is testing: the developer keys, the overlay, the debug dump and the end of a scripted run.
use super::level::Level;
use super::menus::choose_map;
use super::{Camera, Frame, Game};
use crate::render::Scene;
use anyhow::Result;
use macroquad::prelude::*;

/// What the viewer knows that the level doesn't, for the state report.
struct Facts<'a> {
    map: &'a str,
    camera: &'a Camera,
    crouched: bool,
    flying: bool,
    paused: bool,
    /// Smoothed frame time in milliseconds.
    frame_ms: f32,
}

/// The state of play as lines of text. Short for the overlay; full, with every thread, trigger,
/// character, setting and binding, for a dump.
fn state_report(level: &Level, ui: &crate::arena::ui::Ui, facts: &Facts, full: bool) -> Vec<String> {
    let s = level.scene.stats;
    let mut out = vec![format!(
        "ArenaVM {}  {}  map {}{}  {:.0} fps  {:.1} ms  surfaces {}  tris {}  draws {}  cluster {}",
        env!("CARGO_PKG_VERSION"), crate::games::active().slug, facts.map, if facts.paused { "  (paused)" } else { "" },
        1000. / facts.frame_ms.max(0.01), facts.frame_ms, s.batches - s.culled, s.triangles, s.draws,
        s.cluster.map_or("none".to_owned(), |c| c.to_string()),
    )];
    if full {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        out.push(format!("written at unix time {stamp}"));
    }
    let c = facts.camera;
    match &level.player {
        Some(p) if !facts.flying => out.push(format!(
            "feet {:.0} {:.0} {:.0}  yaw {:.0}  pitch {:.0}  velocity {:.0} {:.0} {:.0}  {}{}{}",
            p.feet.x, p.feet.y, p.feet.z, c.yaw.to_degrees(), c.pitch.to_degrees(), p.velocity.x, p.velocity.y, p.velocity.z,
            if p.grounded { "grounded" } else { "airborne" },
            if facts.crouched { " crouched" } else { "" },
            p.ladder.map_or(String::new(), |l| format!(" ladder {l:.0}")),
        )),
        _ => out.push(format!("flying at {:.0} {:.0} {:.0}  yaw {:.0}  pitch {:.0}", c.position.x, c.position.y, c.position.z, c.yaw.to_degrees(), c.pitch.to_degrees())),
    }
    let feet = level.player.as_ref().filter(|_| !facts.flying).map_or(c.position, |p| p.feet);
    out.extend(level.world.report(feet, full));
    match &level.vm {
        Some(vm) => {
            out.push(format!("script threads: {}", vm.threads.len()));
            for thread in vm.threads.iter().take(if full { usize::MAX } else { 8 }) {
                out.push(format!("  {}", vm.describe(thread)));
            }
        }
        None => out.push("no level script".to_owned()),
    }
    let menus = ui.stack.iter().map(|m| if ui.scripted.contains(&m.name) { format!("{} (script)", m.name) } else { m.name.clone() }).collect::<Vec<_>>();
    out.push(format!("menus: {}", if menus.is_empty() { "none".to_owned() } else { menus.join(", ") }));
    if full {
        out.push(format!("huds: {}", ui.huds.join(", ")));
        out.push("settings:".to_owned());
        out.extend(ui.settings.lines().into_iter().map(|l| format!("  {l}")));
        out.push("bindings:".to_owned());
        out.extend(ui.bindings.write().lines().map(|l| format!("  {l}")));
    }
    out
}

/// The overlay: the report in a dark box at the top left, under the developer line.
fn draw_report(lines: &[String]) {
    let size = 16.;
    let width = lines.iter().map(|l| measure_text(l, None, size as u16, 1.).width).fold(0., f32::max);
    draw_rectangle(6., 30., width + 12., lines.len() as f32 * size + 10., Color::new(0., 0., 0., 0.65));
    for (n, line) in lines.iter().enumerate() {
        draw_text(line, 12., 30. + size * (n as f32 + 1.), size, Color::new(0.85, 1., 0.85, 1.));
    }
}

/// A dump goes to `<home>/<game>/dumps/<map>-<time>.txt`.
fn write_dump(map: &str, text: &str) -> Result<std::path::PathBuf> {
    let dir = crate::arena::script::savestate::home().join(crate::games::active().slug).join("dumps");
    std::fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let path = dir.join(format!("{map}-{stamp}.txt"));
    std::fs::write(&path, format!("{text}\n"))?;
    Ok(path)
}

/// Directions for the material report: the view centre, and a few around it when capturing.
fn probes(camera: &Camera) -> Vec<(&'static str, Vec3)> {
    let f = camera.forward();
    let r = f.cross(Vec3::Z).normalize_or_zero();
    let u = r.cross(f);
    vec![
        ("centre", f),
        ("left", (f - r * 0.45).normalize_or_zero()),
        ("right", (f + r * 0.45).normalize_or_zero()),
        ("low", (f - u * 0.3).normalize_or_zero()),
        ("high", (f + u * 0.3).normalize_or_zero()),
    ]
}

/// The material of the nearest indexed surface along a ray. A developer tool: brute force.
fn aimed(scene: &Scene, from: Vec3, dir: Vec3) -> String {
    let map = &scene.map;
    let mut best = (f32::INFINITY, None);
    for (i, s) in map.surfaces.iter().enumerate() {
        if map.shaders[s.shader].flags & 0x80 != 0 {
            continue; // nodraw: collision or shadow casters nobody sees
        }
        let (v, ind) = map.triangulate(s);
        for t in ind.chunks_exact(3) {
            let (a, b, c) = (v[t[0] as usize].position, v[t[1] as usize].position, v[t[2] as usize].position);
            let (e1, e2) = (b - a, c - a);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-6 {
                continue;
            }
            let o = from - a;
            let u = o.dot(p) / det;
            let q = o.cross(e1);
            let w = dir.dot(q) / det;
            let d = e2.dot(q) / det;
            if u >= 0. && w >= 0. && u + w <= 1. && d > 0.5 && d < best.0 {
                best = (d, Some(i));
            }
        }
    }
    match best.1 {
        Some(i) => {
            let s = &map.surfaces[i];
            format!(
                "{} at {:.0}, surface {i}, lightmap {}, kind {}",
                map.shaders[s.shader].name, best.0, s.lightmap, s.kind
            )
        }
        None => "nothing".into(),
    }
}

fn export_folder() -> std::path::PathBuf {
    std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("Documents/ArenaVM Exports")
        .join(crate::games::active().slug)
}

/// `ARENAVM_CAPTURE_EVERY`: each so many frames, a capture beside the run's own, numbered.
pub(super) fn capture_every(every: Option<usize>, path: Option<&std::path::Path>, frame: u64) -> Result<()> {
    if let (Some(every), Some(path)) = (every, path) {
        if frame % every as u64 == 0 {
            let stem = path.with_extension("");
            crate::render::save_capture(&std::path::PathBuf::from(format!("{}-{frame:06}.png", stem.display())))?;
        }
    }
    Ok(())
}

impl Game {
    /// F1, F2, F6 and, with developer keys on, the list of maps and its neighbours.
    pub(super) async fn developer_keys(&mut self) {
        if is_key_pressed(KeyCode::F2) {
            self.screen.fullbright = !self.screen.fullbright;
        }
        if is_key_pressed(KeyCode::F6) {
            // A hand-testing convenience; the full tool is `--extract`.
            let out = export_folder();
            let options = crate::arena::extract::Options {
                out: out.clone(),
                lighting: crate::arena::extract::Lighting::Original,
                anims: Vec::new(),
                scale: 0.0254,
            };
            match crate::arena::extract::run(&mut self.assets, "map", &self.maps[self.index], &options) {
                Ok(()) => self.status = format!("Exported to {}", out.display()),
                Err(error) => self.status = format!("Export failed: {error:#}"),
            }
            println!("{}", self.status);
        }
        if is_key_pressed(KeyCode::F1) {
            self.developer = !self.developer;
        }
        if self.developer {
            if is_key_pressed(KeyCode::GraveAccent) {
                self.hands.look.release();
                self.hands.captured = false;
                self.travel.pending = choose_map(&mut self.ui, &mut self.assets, &self.maps, 0, self.index, None, false, None).await;
            }
            if is_key_pressed(KeyCode::RightBracket) {
                self.travel.pending = Some((self.index + 1) % self.maps.len());
            }
            if is_key_pressed(KeyCode::LeftBracket) {
                self.travel.pending = Some((self.index + self.maps.len() - 1) % self.maps.len());
            }
        }
    }

    /// The capture that ARENAVM_CAPTURE_EVERY asks for of this frame.
    pub(super) fn capture_now_and_then(&self) -> Result<()> {
        capture_every(self.checks.capture_every, self.args.capture.as_deref(), self.frames_drawn)
    }

    /// Count the frame; captures, probes, the overlay and dump. Returns whether a scripted run is over.
    pub(super) fn end_frame(&mut self, frame: &Frame, sim_done: std::time::Instant, world_done: std::time::Instant) -> Result<bool> {
        let Frame { start: frame_start, raw_ms, paused, grabbing, .. } = *frame;
        self.frames_drawn += 1;
        let frame = self.frames_drawn;
        self.capture_now_and_then()?;
        if is_key_pressed(KeyCode::T) || self.args.frames.is_some_and(|limit| frame >= limit) {
            let dirs = probes(&self.camera);
            for (label, dir) in dirs {
                println!("{label}: {}", aimed(&self.level.scene, self.camera.position, dir));
            }
            // ARENAVM_PROBE="px py ..." names the material at window fractions 0..1.
            if let Ok(list) = std::env::var("ARENAVM_PROBE") {
                let v = list.split_whitespace().filter_map(|t| t.parse::<f32>().ok()).collect::<Vec<_>>();
                let f = self.camera.forward();
                let r = f.cross(Vec3::Z).normalize_or_zero();
                let u = r.cross(f);
                let half = (37.5f32).to_radians().tan();
                let aspect = screen_width() / screen_height();
                for pair in v.chunks_exact(2) {
                    let dir = (f + r * (pair[0] * 2. - 1.) * half * aspect + u * (1. - pair[1] * 2.) * half).normalize_or_zero();
                    println!("probe {} {}: {}", pair[0], pair[1], aimed(&self.level.scene, self.camera.position, dir));
                }
            }
        }
        // A finished drive ends a scripted run a few seconds later, as the frame count would.
        let drive_over = self.args.frames.is_some() && self.checks.drive_done_at.is_some_and(|at| self.time - at > 4.);
        if self.args.frames.is_some_and(|limit| frame >= limit) || drive_over {
            if std::env::var_os("ARENAVM_TRACE_FX").is_some() {
                for line in crate::arena::script::fx::near(&self.level.world, self.camera.position, 600.) {
                    println!("{line}");
                }
            }
            println!("Controller: {}", if self.hands.input.connected() { "connected" } else { "not found" });
            println!("At the end: {} at {:.1} s of play, {} shots, {} hits, health {:.0}, armour {:.0}, ammunition {:?}, player at {:.0}, objectives {:?}", self.maps[self.index], self.level.world.time, self.level.world.arsenal.shots, self.level.world.arsenal.hits, self.level.world.player_health, self.level.world.arsenal.armor, self.level.world.arsenal.ammo, self.level.player.as_ref().map_or(self.camera.position, |p| p.feet), self.level.world.objectives.list.iter().filter(|o| o.shown).map(|o| (o.name.as_str(), o.complete)).collect::<Vec<_>>());
            if let Some(path) = &self.args.capture {
                crate::render::save_capture(path)?;
            }
            return Ok(true);
        }
        // Developer overlay while Caps Lock is on (if Game Options allows it), and a full dump to
        // a text file on the Debug Dump key, for whoever is chasing a problem.
        let overlay = self.ui.settings.on("arenavm_overlay") && crate::platform::caps_lock_on();
        let dump = !grabbing && self.ui.bindings.pressed(&self.hands.input, "arenavm_dump");
        // The dump's text is kept each second for a crash report.
        let keep = (self.time - self.screen.kept_at).abs() >= 1.;
        if keep {
            self.screen.kept_at = self.time;
            let facts = Facts { map: &self.maps[self.index], camera: &self.camera, crouched: self.stance.crouched, flying: self.flying, paused, frame_ms: self.screen.frame_ms };
            crate::arena::crash::keep(state_report(&self.level, &self.ui, &facts, true).join("\n"));
        }
        if self.checks.crash_at.is_some_and(|at| self.level.world.time >= at) {
            panic!("ARENAVM_CRASH_AT: a crash asked for at {:.1} s of play", self.level.world.time);
        }
        if overlay || dump {
            let facts = Facts { map: &self.maps[self.index], camera: &self.camera, crouched: self.stance.crouched, flying: self.flying, paused, frame_ms: self.screen.frame_ms };
            if overlay {
                draw_report(&state_report(&self.level, &self.ui, &facts, false));
            }
            if dump {
                let text = state_report(&self.level, &self.ui, &facts, true).join("\n");
                let message = match write_dump(&self.maps[self.index], &text) {
                    Ok(path) => format!("Debug dump saved: {}", path.display()),
                    Err(error) => format!("Debug dump failed: {error:#}"),
                };
                println!("{message}");
                self.notice = Some((message, self.level.world.time + 4.));
            }
        }
        if self.checks.trace_frame {
            let ms = |a: std::time::Instant, b: std::time::Instant| (b - a).as_secs_f32() * 1000.;
            let s = self.level.scene.stats;
            println!(
                "frame {frame} {raw_ms:.1} ms  sim {:.1}  world {:.1}  ui {:.1}  surfaces {} of {}  tris {}  draws {}  cluster {:?}  {}",
                ms(frame_start, sim_done), ms(sim_done, world_done), ms(world_done, std::time::Instant::now()),
                s.batches - s.culled, s.batches, s.triangles, s.draws, s.cluster, self.level.world.fx.summary(),
            );
        }
        Ok(false)
    }
}
