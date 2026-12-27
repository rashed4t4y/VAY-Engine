//! Load only the bundled, static glTF examples. Each GLB supplies geometry and
//! transforms, while the preview assigns the two colors for picking tests.
use super::{Mat4, Object, Quat, Sample, Scene, Shape, Triangle, Vec3};
use std::sync::Arc;

pub(super) fn load(sample: Sample, bytes: &[u8]) -> Scene {
    let gltf = gltf::Gltf::from_slice(bytes).expect("valid bundled instance scene");
    let blob = gltf.blob.as_deref().expect("embedded GLB buffer");
    let mesh = gltf.meshes().next().expect("crystal");
    let primitive = mesh.primitives().next().expect("triangle list");
    let reader = primitive.reader(|_| Some(blob));
    let points: Vec<_> = reader.read_positions().unwrap().map(Vec3::from).collect();
    let indices: Vec<_> = reader.read_indices().unwrap().into_u32().collect();
    let triangles: Arc<[Triangle]> = indices
        .chunks_exact(3)
        .map(|i| [i[0], i[1], i[2]].map(|j| points[j as usize]))
        .collect();

    let mut objects = Vec::new();
    for root in gltf.default_scene().unwrap().nodes() {
        visit(root, Mat4::IDENTITY, "", &triangles, &mut objects);
    }
    Scene {
        objects,
        selected: 0,
        sample,
        camera: sample.camera(),
        history: Default::default(),
    }
}

// Keep the complete ancestor matrix. A rotation under nonuniform scale
// can introduce shear, which a decomposed world transform would lose.
fn visit(
    node: gltf::Node<'_>,
    parent: Mat4,
    path: &str,
    triangles: &Arc<[Triangle]>,
    objects: &mut Vec<Object>,
) {
    let name = node.name().unwrap_or("Node");
    let path = if path.is_empty() {
        name.to_owned()
    } else {
        format!("{path} / {name}")
    };
    if let Some(mesh) = node.mesh() {
        // Both fixtures have a single shared mesh. Only the child TRS is editable.
        assert_eq!(mesh.index(), 0);
        let (translation, rotation, scale) = node.transform().decomposed();
        let (x, y, z) = Quat::from_array(rotation).to_euler(glam::EulerRot::XYZ);
        objects.push(Object {
            id: node.index(),
            name: name.into(),
            path: path.clone(),
            parent,
            shape: Shape::Mesh(triangles.clone()),
            pos: translation.into(),
            // Quaternion decomposition can produce negative zero in the inspector.
            rot: Vec3::new(x, y, z).map(|a| if a == 0. { 0. } else { a.to_degrees() }),
            scale: scale.into(),
            color: if name == "Copper" {
                Vec3::new(1., 0.53, 0.22)
            } else {
                Vec3::new(0.16, 0.85, 0.78)
            },
        });
    }
    let world = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
    for child in node.children() {
        visit(child, world, &path, triangles, objects);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_rotation_then_scale_preserves_shear_and_sibling() {
        let scene = Sample::Nested.scene();
        let [rear, front] = &scene.objects[..] else {
            panic!("expected two crystal nodes");
        };
        assert_eq!(front.path, "Stretch / Pivot / Copper");
        assert_eq!(rear.path, "Rear pivot / Teal");
        assert_eq!(
            rear.triangles(),
            Sample::Instances.scene().objects[0].triangles()
        );
        let (Shape::Mesh(a), Shape::Mesh(b)) = (&rear.shape, &front.shape) else {
            panic!("expected shared geometry");
        };
        assert!(Arc::ptr_eq(a, b));

        // Independent point-by-point oracle. Rotating *after* stretching or
        // dropping the shear during a world TRS decomposition changes the tips.
        let pivot = Quat::from_rotation_z(35_f32.to_radians());
        let spin = Quat::from_rotation_y(21_f32.to_radians());
        let expected = |p: Vec3| {
            let local = Vec3::new(0.25, 0., 0.) + spin * p;
            let rotated = Vec3::new(-0.65, -0.35, 1.) + pivot * local;
            Vec3::new(0.05, 0.04, 0.) + Vec3::new(1.35, 0.72, 1.1) * rotated
        };
        for (vertex, world) in b
            .iter()
            .flatten()
            .zip(front.triangles().into_iter().flatten())
        {
            assert!(world.abs_diff_eq(expected(*vertex), 1e-5));
        }
    }

    #[test]
    fn nested_frame_pick_and_undo_with_teal_selected() {
        let mut scene = Sample::Nested.scene();
        let view = scene.camera.matrix(1.);
        let copper = scene.pick(view, 0., 0.).unwrap();
        scene.selected = copper;
        let object = &scene.objects[copper];
        assert_eq!(object.id, 3);
        let before = object.transform();
        let rendered = object.triangles();
        for aspect in [0.55, 1., 1.9] {
            scene.camera.frame(object, aspect);
            let m = scene.camera.matrix(aspect);
            assert!(scene
                .camera
                .target
                .abs_diff_eq(Vec3::new(-0.5510362, -0.1087562, 1.1), 1e-5));
            assert_eq!(scene.pick(m, 0., 0.), Some(copper));
            for vertex in rendered.iter().flatten() {
                let p = m.project_point3(*vertex);
                assert!(p.x.abs() < 1. && p.y.abs() < 1. && (0.0..1.0).contains(&p.z));
            }
        }
        scene.reset_camera();
        scene.objects[copper].pos.x = 2.5;
        let moved = scene.objects[copper].transform();
        scene.history.edit(before, moved, false);
        let teal = scene.pick(view, 0., 0.).unwrap();
        scene.selected = teal;
        assert_eq!(scene.objects[teal].id, 1);
        let neighbor = scene.objects[teal].transform();
        scene.undo();
        assert_eq!(scene.selected, teal);
        assert_eq!(scene.objects[teal].transform(), neighbor);
        assert_eq!(scene.objects[copper].transform(), before);
        assert_eq!(scene.objects[copper].triangles(), rendered);
        assert_eq!(scene.pick(view, 0., 0.), Some(copper));
        scene.redo();
        assert_eq!(scene.selected, teal);
        assert_eq!(scene.objects[copper].transform(), moved);
        assert_eq!(scene.pick(view, 0., 0.), Some(teal));
    }

    #[test]
    fn one_mesh_two_parents_pick_frame_move_and_undo() {
        let mut s = Sample::Instances.scene();
        assert_eq!(s.objects.len(), 2);
        let [rear, front] = &s.objects[..] else {
            unreachable!()
        };
        let (Shape::Mesh(a), Shape::Mesh(b)) = (&rear.shape, &front.shape) else {
            unreachable!()
        };
        assert!(Arc::ptr_eq(a, b));
        assert_eq!(a.len(), 80);
        assert_ne!(rear.parent, front.parent);
        let rear_world = rear.triangles();
        let front_world = front.triangles();
        let before = front.transform();
        let center = front.parent.transform_point3(front.pos);
        assert!(center.abs_diff_eq(Vec3::new(-0.54769, -0.07062, 1.15), 0.0001));
        for aspect in [0.5, 1., 2.] {
            assert_eq!(s.pick(s.camera.matrix(aspect), 0., 0.), Some(1));
        }
        s.selected = 1;
        s.camera.frame(&s.objects[s.selected], 0.65);
        assert_eq!(s.camera.target, center);
        let m = s.camera.matrix(0.65);
        for v in front_world.iter().flatten() {
            let p = m.project_point3(*v);
            assert!(p.x.abs() < 1. && p.y.abs() < 1. && (0.0..1.0).contains(&p.z));
        }
        let m = s.sample.camera().matrix(1.);
        s.objects[1].pos.x = 4.;
        s.history.record(before);
        assert_eq!(s.pick(m, 0., 0.), Some(0));
        assert_eq!(s.objects[0].triangles(), rear_world);
        // Editing must follow the node even if selection and draw order change.
        s.objects.swap(0, 1);
        s.undo();
        assert_eq!(s.objects[0].triangles(), front_world);
        assert_eq!(s.objects[1].triangles(), rear_world);
        assert_eq!(s.pick(m, 0., 0.), Some(0));
        s.redo();
        assert_eq!(s.pick(m, 0., 0.), Some(1));
        assert_eq!(s.objects[1].triangles(), rear_world);
    }
}
