//! With small files made up here; the game's own are looked at by `--arena-check`.
use super::*;

fn put(out: &mut Vec<u8>, ints: &[i32]) {
    out.extend(ints.iter().flat_map(|i| i.to_le_bytes()));
}
fn floats(out: &mut Vec<u8>, floats: &[f32]) {
    out.extend(floats.iter().flat_map(|f| f.to_le_bytes()));
}
fn name(out: &mut Vec<u8>, text: &str, size: usize) {
    out.extend(text.bytes().chain(std::iter::repeat(0)).take(size));
}
/// One triangle in two frames, the second 8 units higher, with a tag that turns a quarter round and
/// goes up with it; and, as one of the game's files has, the stub of a second surface.
pub(crate) fn small_md3(tag: &str, material: &str) -> Vec<u8> {
    let mut b = b"IDP3".to_vec();
    put(&mut b, &[15]);
    name(&mut b, "made up", 64);
    let (tags, surfaces) = (108 + 2 * 56, 108 + 2 * 56 + 2 * 112);
    put(&mut b, &[0, 2, 1, 2, 0, 108, tags, surfaces, 0]);
    for z in [0., 8.] {
        floats(&mut b, &[0., 0., z, 4., 4., z, 0., 0., 0., 6.]);
        name(&mut b, "", 16);
    }
    for (z, axes) in [(10., [1., 0., 0., 0., 1., 0., 0., 0., 1.]), (18., [0., 1., 0., -1., 0., 0., 0., 0., 1.])] {
        name(&mut b, tag, 64);
        floats(&mut b, &[1., 0., z]);
        floats(&mut b, &axes);
    }
    b.extend(b"IDP3");
    name(&mut b, "Skin_A", 64);
    let (shaders, uv) = (108 + 12, 108 + 12 + 68);
    let points = uv + 24;
    put(&mut b, &[0, 2, 1, 3, 1, 108, shaders, uv, points, points + 48]);
    put(&mut b, &[0, 1, 2]);
    name(&mut b, material, 64);
    put(&mut b, &[0]);
    floats(&mut b, &[0., 0., 1., 0., 0., 1.]);
    for z in [0, 8 * 64] {
        for (x, y) in [(0, 0), (4 * 64, 0), (0, 4 * 64)] {
            b.extend([x, y, z].iter().flat_map(|v: &i16| v.to_le_bytes()));
            b.extend([0, 0]);
        }
    }
    b.extend(b"IDP3");
    name(&mut b, "stub", 64);
    put(&mut b, &[0; 10]);
    b
}
/// One triangle on the second of two bones, which in the second frame stands 16 units along x and
/// is turned a quarter round, and a tag on that bone.
pub(crate) fn small_mdr(tag: &str) -> Vec<u8> {
    let mut b = b"RDM5".to_vec();
    put(&mut b, &[2]);
    name(&mut b, "made up", 64);
    let frame = 40 + 2 * 24;
    let (level, size) = (104 + 2 * frame, 12 + 168 + 3 * 44 + 12);
    put(&mut b, &[2, 2, -104, 1, level, 1, level + size, level + size + 36]);
    let still = [1., 0., 0., 0., 1., 0., 0., 0., 1.];
    // Row by row: x goes to y, and y to -x.
    let turned = [0., -1., 0., 1., 0., 0., 0., 0., 1.];
    for (x, turn, lo, hi) in [(0., still, [0., 0., 0.], [4., 4., 0.]), (16., turned, [12., 0., 0.], [16., 4., 0.])] {
        floats(&mut b, &lo);
        floats(&mut b, &hi);
        floats(&mut b, &[0.; 4]);
        for (x, turn) in [(0., still), (x, turn)] {
            for place in [x, 0., 0.] {
                b.extend(((place * 64. + 32768.) as u16).to_le_bytes());
            }
            for part in turn {
                b.extend(((part * 32766. + 32768.) as u16).to_le_bytes());
            }
        }
    }
    put(&mut b, &[1, 12, size]);
    put(&mut b, &[0]);
    name(&mut b, "Torso", 64);
    name(&mut b, "", 64);
    let triangles = 168 + 3 * 44;
    put(&mut b, &[0, 0, 3, 168, 1, triangles, 0, triangles + 12, triangles + 12]);
    for (x, y) in [(0., 0.), (4., 0.), (0., 4.)] {
        floats(&mut b, &[1., 0., 0., x, y]);
        put(&mut b, &[1, 1]);
        floats(&mut b, &[1., x, y, 0.]);
    }
    put(&mut b, &[0, 1, 2]);
    put(&mut b, &[1]);
    name(&mut b, tag, 32);
    b
}
fn near(a: Vec3, b: Vec3) -> bool {
    a.distance(b) < 0.02
}

/// R-EF-003 TC-1 (C1): an MD3 model's vertices, tags and material at a frame and between two.
#[test]
fn an_md3_is_drawn_at_the_frame_asked_for() {
    let m = Model::parse(&small_md3("Tag_Top", "Models\\A.tga"), "a.md3").unwrap();
    assert_eq!((m.frames(), m.surfaces.len(), &m.tags[..]), (2, 1, &["tag_top".to_owned()][..]));
    assert_eq!((m.surfaces[0].name.as_str(), &m.surfaces[0].shaders[..]), ("skin_a", &["models/a.tga".to_owned()][..]));
    assert_eq!(m.shapes(Pose::still(1))[0].positions[1], vec3(4., 0., 8.));
    let half = Pose { from: 0, to: 1, blend: 0.5 };
    assert_eq!(m.shapes(half)[0].positions[2], vec3(0., 4., 4.));
    assert!(near(m.shapes(half)[0].normals[0], Vec3::Z));
    let tag = m.tag("tag_top", half).unwrap();
    assert!(near(tag.translation, vec3(1., 0., 14.)));
    assert!(near(tag.rotation * Vec3::X, vec3(1., 1., 0.).normalize()));
    assert_eq!(m.shapes(Pose::still(99)), m.shapes(Pose::still(1)), "past the last frame is the last");
    assert!(m.tag("tag_none", half).is_none());
    m.verify().unwrap();
}
/// R-EF-003 TC-1 (C2): an MDR model's vertices and tags follow its bones.
#[test]
fn an_mdr_moves_with_its_bones() {
    let m = Model::parse(&small_mdr("tag_head"), "a.mdr").unwrap();
    assert_eq!((m.frames(), m.surfaces[0].name.as_str()), (2, "torso"));
    assert!(near(m.shapes(Pose::still(0))[0].positions[1], vec3(4., 0., 0.)));
    let shape = &m.shapes(Pose::still(1))[0];
    assert!(near(shape.positions[1], vec3(16., 4., 0.)) && near(shape.positions[2], vec3(12., 0., 0.)));
    assert!(near(shape.normals[0], Vec3::Y));
    let tag = m.tag("tag_head", Pose::still(1)).unwrap();
    assert!(near(tag.translation, vec3(16., 0., 0.)) && near(tag.rotation * Vec3::X, Vec3::Y));
    assert!(near(m.shapes(Pose { from: 0, to: 1, blend: 0.5 })[0].positions[0], vec3(8., 0., 0.)));
    m.verify().unwrap();
}
/// R-EF-003 TC-1 (C2): 18 of the game's bodies have vertices whose normal is no number.
#[test]
fn an_mdr_vertex_without_a_normal_is_drawn() {
    let mut data = small_mdr("tag_head");
    let first = 104 + 2 * (40 + 2 * 24) + 12 + 168;
    for i in 0..3 {
        data[first + i * 4..][..4].copy_from_slice(&f32::NAN.to_le_bytes());
    }
    let m = Model::parse(&data, "a.mdr").unwrap();
    let shape = &m.shapes(Pose::still(0))[0];
    assert_eq!(shape.normals[0], Vec3::ZERO);
    assert!(near(shape.normals[1], Vec3::X) && near(shape.positions[1], vec3(4., 0., 0.)));
    m.verify().unwrap();
}
#[test]
fn a_damaged_model_is_an_error() {
    for whole in [small_md3("tag_a", "a"), small_mdr("tag_a")] {
        // The stub at the end of the first is all that may be cut short, and its own fields are read.
        for size in [3, 60, 100, 150, 300, whole.len() - 60] {
            assert!(Model::parse(&whole[..size], "cut").is_err(), "{size}");
        }
    }
}
/// R-EF-003 TC-2 (C3): legs, torso and head are joined at the tags, whichever format each is.
#[test]
fn parts_are_joined_at_their_tags() {
    let legs = Rc::new(Model::parse(&small_mdr("tag_torso"), "legs").unwrap());
    let body = Rc::new(Model::parse(&small_md3("tag_head", "a"), "body").unwrap());
    let mut whole = Assembly::single(Part::new(legs, Skin::default()));
    let torso = whole.attach(0, "tag_torso", Part::new(body.clone(), Skin::default())).unwrap();
    let head = whole.attach(torso, "tag_head", Part::new(body.clone(), Skin::default())).unwrap();
    assert!(whole.attach(0, "tag_head", Part::new(body, Skin::default())).is_err(), "no such tag there");
    whole.parts[0].pose = Pose::still(1);
    whole.parts[torso].pose = Pose::still(1);
    let places = whole.places();
    // The legs' tag is 16 along x and turned a quarter; the torso's is 1 along its own x and 18 up,
    // and turned another quarter.
    assert!(near(places[torso].unwrap().translation, vec3(16., 0., 0.)));
    assert!(near(places[head].unwrap().translation, vec3(16., 1., 18.)));
    assert!(near(places[head].unwrap().rotation * Vec3::X, -Vec3::X));
    whole.parts[head].joint.as_mut().unwrap().turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    assert!(near(whole.places()[head].unwrap().rotation * Vec3::X, -Vec3::Y));
    whole.parts[torso].scale = 2.;
    assert!(near(whole.places()[head].unwrap().translation, vec3(16., 2., 36.)));
}
#[test]
fn a_skin_dresses_surfaces_and_passes_over_tags() {
    let skin = Skin::parse("H_Head,Models\\Heads/a.tga\r\ntag_head,\nl_legs, legs/b\n");
    assert_eq!(skin.0.len(), 2);
    let surface = |name: &str, shaders: &[&str]| Surface { name: name.into(), shaders: shaders.iter().map(|s| s.to_string()).collect(), uv: vec![], indices: vec![] };
    assert_eq!(skin.material(&surface("h_head", &["own"])), Some("models/heads/a.tga"));
    assert_eq!(skin.material(&surface("other", &["own"])), Some("own"));
    assert_eq!(skin.material(&surface("other", &[])), None);
}
#[test]
fn clips_are_read_in_both_forms() {
    let clips = clips("sex f\n// a comment\nBOTH_A 10 4 -1 20\n20\t2\t0\t10\t// TORSO_B (walk)\n22 5 0 10 //TORSO_C\n27 2 2 10 //LEGS_D\n29 3 0 10 //LEGS_E\nfootsteps boot\nNAMED 5 2 0 10\n");
    assert_eq!(clips.len(), 6);
    assert_eq!(clips["BOTH_A"].pose(0.075), Pose { from: 11, to: 12, blend: 0.5 });
    assert_eq!(clips["BOTH_A"].pose(9.), Pose { from: 13, to: 13, blend: 0. }, "stops on its last");
    assert_eq!(clips["TORSO_B"].pose(9.), Pose { from: 21, to: 21, blend: 0. }, "0 stops where the name comes last");
    assert_eq!(clips["LEGS_D"].pose(0.15), Pose { from: 21, to: 20, blend: 0.5 }, "goes round, the torso's frames taken off");
    assert_eq!(clips["LEGS_E"].first, 22);
    assert_eq!(clips["NAMED"].pose(0.15), Pose { from: 6, to: 5, blend: 0.5 }, "goes round");
}
