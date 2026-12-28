//! Alice's own model and the check of her skeletal data.
use crate::skeletal::{Animation, Definition, Skeleton};
use crate::assets::Assets;
use anyhow::{ensure, Context, Result};

impl Definition {
    pub fn alice(assets: &mut Assets) -> Result<Self> {
        let def = Self::load(assets, "models/alice.tik")?;
        ensure!(!def.model.is_empty(), "Missing Alice skeleton");
        Ok(def)
    }
}

pub fn check(assets: &mut Assets) -> Result<()> {
    let def = Definition::alice(assets)?;
    let skeleton = Skeleton::parse(&assets.read(&format!("{}/{}", def.path, def.model))?)?;
    let names = assets
        .names()
        .filter(|n| n.starts_with("models/alice/") && n.ends_with(".ska"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let mut total = 0;
    let mut worst_error = 0.0f32;
    for name in &names {
        let anim = Animation::parse(&assets.read(name)?, skeleton.bones.len())
            .with_context(|| name.clone())?;
        for frame in &anim.frames {
            let world = skeleton.global_pose(&frame.pose);
            for surface in &skeleton.surfaces {
                for vertex in &surface.vertices {
                    let p = vertex.position(&world);
                    ensure!(p.is_finite(), "Non-finite skinned position in {name}");
                    let error = (frame.min - p).max(p - frame.max).max_element().max(0.);
                    worst_error = worst_error.max(error);
                    ensure!(
                        error < 4.,
                        "Skin exceeds stored bounds by {error} in {name}"
                    );
                }
            }
        }
        println!("OK {name}: {} frames", anim.frames.len());
        total += anim.frames.len();
    }
    println!("PASS: {} bones, {} surfaces, {} clips, {total} frames; worst bounds error {worst_error:.3} units",skeleton.bones.len(),skeleton.surfaces.len(),names.len());
    Ok(())
}
