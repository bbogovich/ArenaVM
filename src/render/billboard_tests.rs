//! Unit tests of how surfaces are turned, sorted and layered.

use super::*;

#[test]
fn a_rope_with_no_skin_takes_only_what_its_game_declares() {
    let declaring = Drawing { rope_skin: Some("hers"), ..Drawing::NONE };
    assert_eq!(rope_skins(Some("brush"), &declaring).collect::<Vec<_>>(), ["brush", "hers"]);
    assert_eq!(rope_skins(None, &declaring).collect::<Vec<_>>(), ["hers", "hers"]);
    assert_eq!(rope_skins(Some("brush"), &Drawing::NONE).collect::<Vec<_>>(), ["brush"]);
    assert_eq!(rope_skins(None, &Drawing::NONE).count(), 0);
}

#[test]
fn a_surface_that_moves_its_vertices_is_culled_unless_the_game_never_does() {
    let never = Drawing { moving_never_culled: true, ..Drawing::NONE };
    assert_eq!([false, true].map(|moving| may_cull(moving, &Drawing::NONE)), [true, true]);
    assert_eq!([false, true].map(|moving| may_cull(moving, &never)), [true, false]);
}

#[test]
fn a_placed_surface_is_sorted_by_its_middle_or_the_models_origin() {
    let corners = [vec3(10., 0., 0.), vec3(20., 0., 6.)];
    let by_origin = Drawing { placed_sorted_by_origin: true, ..Drawing::NONE };
    assert_eq!(placed_center(corners.into_iter(), Vec3::X, &Drawing::NONE), vec3(15., 0., 3.));
    assert_eq!(placed_center(corners.into_iter(), Vec3::X, &by_origin), Vec3::X);
}

#[test]
fn terrain_shows_the_side_its_normals_point_to() {
    let corner = |x: f32, y: f32, z: f32| crate::bsp::MapVertex { position: vec3(x, y, 0.), normal: vec3(0., 0., z), uv: Vec2::ZERO, light_uv: Vec2::ZERO, color: [255; 4] };
    for z in [1., -1.] {
        let tile = [corner(0., 0., z), corner(1., 0., z), corner(0., 1., z)];
        let mut indices = [0, 1, 2];
        wind_by_normals(&tile, &mut indices);
        let points = indices.map(|i| tile[i as usize].position);
        assert!(crate::materials::FaceSide::Front.visible(points, vec3(0., 0., z * 9.)));
        assert!(!crate::materials::FaceSide::Front.visible(points, vec3(0., 0., z * -9.)));
    }
}

#[test]
fn leading_lightmap_keeps_opaque_destination_before_clock_detail_and_glow() {
    let specs = crate::materials::parse("clock\n{\nsurfaceparm nolightmap\n{\nmap $lightmap\nrgbGen identity\n}\n{\nmap detail\nblendfunc GL_DST_COLOR GL_SRC_COLOR\n}\n{\nmap face\nblendfunc filter\n}\n{\nmap face\nblendfunc add\n}\n}\nstone\n{\n{\nmap $lightmap\n}\n{\nmap stone\nblendfunc filter\n}\n}").unwrap();
    let clock = world_stages(Some(&specs["clock"]));
    assert_eq!(clock.iter().map(|s| s.blend).collect::<Vec<_>>(),
        [Blend::Opaque, Blend::DoubleFilter, Blend::Filter, Blend::Add]);
    assert_eq!(clock[0].images, ["$whiteimage"]);
    // Ordinary lightmapped walls retain their single-draw fast path.
    assert_eq!(world_stages(Some(&specs["stone"])).len(), 1);
}

#[test]
fn flame_keeps_its_mount_height_width_and_uvs_while_camera_orbits() {
    let positions = [
        vec3(-6., 0., 14.),
        vec3(6., 0., 14.),
        vec3(6., 0., 46.),
        vec3(-6., 0., 46.),
    ];
    // Include a tilted authored axis, alternate vertex order, extreme UVs,
    // and a camera directly along the axis (degenerate facing direction).
    for rotation in [Quat::IDENTITY, Quat::from_rotation_x(0.7)] {
        for shift in 0..4 {
            for camera in [vec3(100., 100., 50.), vec3(-100., 2., 4.), Vec3::Z * 100.] {
                let mut quad = (0..4)
                    .map(|i| Vertex {
                        position: rotation * positions[(i + shift) % 4],
                        uv: vec2(i as f32 + 17.3, -4.8),
                        color: [255; 4],
                        normal: Vec4::ZERO,
                    })
                    .collect::<Vec<_>>();
                let uvs = quad.iter().map(|v| v.uv).collect::<Vec<_>>();
                axial_billboard(&mut quad, rotation * camera);
                let center = quad.iter().map(|v| v.position).sum::<Vec3>() * 0.25;
                assert!(center.distance(rotation * Vec3::Z * 30.) < 0.001);
                for (i, v) in quad.iter().enumerate() {
                    let local = rotation.conjugate() * v.position;
                    assert!(local.is_finite());
                    assert!((local.z - positions[(i + shift) % 4].z).abs() < 0.001);
                    assert!((local.truncate().length() - 6.).abs() < 0.001);
                    assert_eq!(v.uv, uvs[i]);
                }
            }
        }
    }
}
