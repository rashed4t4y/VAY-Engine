//! Load only the bundled, static glTF example. The GLB supplies geometry and
//! transforms, while the preview assigns the two colors for picking tests.
use super::{Mat4, Object, Quat, Scene, Shape, Triangle, Vec3};
use std::sync::Arc;

pub(super) fn scene() -> Scene {
    let gltf = gltf::Gltf::from_slice(include_bytes!("../docs/instances.glb"))
        .expect("valid bundled instance scene");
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
    for parent in gltf.default_scene().unwrap().nodes() {
        let world = Mat4::from_cols_array_2d(&parent.transform().matrix());
        for node in parent.children() {
            assert_eq!(node.mesh().unwrap().index(), mesh.index());
            let (translation, rotation, scale) = node.transform().decomposed();
            let (x, y, z) = Quat::from_array(rotation).to_euler(glam::EulerRot::XYZ);
            let name = node.name().unwrap();
            objects.push(Object {
                // Nodes 1 and 3 share mesh 0. The node indices belong to this
                // version of the embedded asset and survive draw-order changes.
                id: node.index(),
                name: name.into(),
                parent: world,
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
    }
    let sample = super::Sample::Instances;
    Scene {
        objects,
        selected: 0,
        sample,
        camera: sample.camera(),
        history: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_mesh_two_parents_pick_frame_move_and_undo() {
        let mut s = scene();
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
