//! A small fixed-step 3D game. Only the ball moves. All solid surfaces
//! are axis-aligned boxes in world space. The editor scene stays untouched.
use super::{egui, Mat4, Object, OrbitCamera, Scene, Shape, Vec3};

const DT: f64 = 1.0 / 120.0;
const RADIUS: f32 = 0.36;
const SPAWN: Vec3 = Vec3::new(-2.65, 0.37, 1.95);
const GOAL: Vec3 = Vec3::new(2.65, 0.003, -1.9);
const WALL: Vec3 = Vec3::new(0.27, 0.47, 0.68);
const STEP: Vec3 = Vec3::new(0.57, 0.44, 0.9);

#[derive(Clone, Copy)]
struct Block {
    pos: Vec3,
    half: Vec3,
    tint: Vec3,
}
const fn block(pos: [f32; 3], half: [f32; 3], tint: Vec3) -> Block {
    Block {
        pos: Vec3::from_array(pos),
        half: Vec3::from_array(half),
        tint,
    }
}
const SOLIDS: [Block; 8] = [
    block([0., -0.2, 0.], [4., 0.2, 3.25], Vec3::new(0.11, 0.19, 0.32)),
    block([-3.9, 0.35, 0.], [0.1, 0.35, 3.25], WALL),
    block([3.9, 0.35, 0.], [0.1, 0.35, 3.25], WALL),
    block([0., 0.35, -3.15], [3.8, 0.35, 0.1], WALL),
    block([0., 0.35, 3.15], [3.8, 0.35, 0.1], WALL),
    block([-1.88, 0.29, 0.25], [1.92, 0.29, 0.22], STEP),
    block([1.88, 0.29, -0.35], [1.92, 0.29, 0.22], STEP),
    block([0., 0.23, -1.85], [0.54, 0.23, 0.54], STEP),
];

// Project the upper edges of each box onto the arena floor. Rebuild this
// small mesh only when the light moves, including while play is paused.
fn floor_shadows(sun: Vec3) -> Shape {
    let mut faces = Vec::new();
    for block in &SOLIDS[1..] {
        let h = block.half;
        let top = block.pos + Vec3::Y * h.y;
        let corners = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(x, z)| top + Vec3::new(x * h.x, 0., z * h.z));
        for j in 0..4 {
            let a = corners[j];
            let b = corners[(j + 1) % 4];
            let shade = |p: Vec3| {
                let q = p - sun * (p.y / sun.y);
                Vec3::new(q.x.clamp(-3.8, 3.8), 0.002, q.z.clamp(-3.05, 3.05))
            };
            let c = shade(a);
            let d = shade(b);
            let a = Vec3::new(a.x, 0.002, a.z);
            let b = Vec3::new(b.x, 0.002, b.z);
            for mut tri in [[a, b, c], [b, c, d]] {
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).y < 0. {
                    tri.swap(1, 2);
                }
                faces.push(tri);
            }
        }
    }
    Shape::Mesh(faces.into())
}

struct Ball {
    pos: Vec3,
    velocity: Vec3,
    grounded: bool,
}
impl Ball {
    // Closest point on each box gives a true sphere normal on edges and
    // corners. At the bounded speed below no step can cross a whole radius.
    fn resolve(&mut self, b: Block) {
        let near = (self.pos - b.pos).clamp(-b.half, b.half) + b.pos;
        let delta = self.pos - near;
        let d = delta.length();
        if d >= RADIUS || d <= f32::EPSILON {
            return;
        }
        let n = delta / d;
        self.pos += n * (RADIUS - d);
        let speed = self.velocity.dot(n);
        if speed < 0. {
            let bounce = if n.y > 0.65 { 0. } else { 0.22 };
            self.velocity -= n * ((1. + bounce) * speed);
        }
        self.grounded |= n.y > 0.65 && self.velocity.y <= 0.01;
    }
    fn step(&mut self, input: Vec3, jump: bool) {
        let dt = DT as f32;
        let aim = input.normalize_or_zero() * 4.7;
        let response = if self.grounded { 16. } else { 4. };
        let horizontal = Vec3::new(self.velocity.x, 0., self.velocity.z);
        self.velocity += (aim - horizontal) * (1. - (-response * dt).exp());
        if self.grounded && jump {
            self.velocity.y = 5.6;
        }
        self.velocity.y = (self.velocity.y - 13. * dt).max(-15.);
        self.pos += self.velocity * dt;
        self.grounded = false;
        for b in SOLIDS {
            self.resolve(b);
        }
    }
}

pub(super) struct Playground {
    pub(super) scene: Scene,
    ball: Ball,
    previous: Vec3,
    remainder: f64,
    jump: bool,
    paused: bool,
    won: bool,
    ticks: u64,
    azimuth: f32,
    height: f32,
    pub(super) ambient: f32,
}

fn camera() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        yaw: 0.,
        pitch: 0.87,
        distance: 12.,
    }
}
impl Default for Playground {
    fn default() -> Self {
        let mut objects = Vec::new();
        let mut add = |name: &str, shape: Shape, pos, scale, color| {
            objects.push(Object {
                id: objects.len(),
                name: name.to_owned(),
                path: String::new(),
                parent: Mat4::IDENTITY,
                shape,
                pos,
                rot: Vec3::ZERO,
                scale,
                color,
            });
        };
        add(
            "Ball",
            Shape::Sphere,
            SPAWN,
            Vec3::splat(RADIUS),
            Vec3::new(1., 0.48, 0.11),
        );
        add(
            "Goal",
            Shape::Plane,
            GOAL,
            Vec3::new(0.60, 1., 0.60),
            Vec3::new(0.1, 1., 0.68),
        );
        // A contact marker shrinks as the ball rises above the nearest floor.
        let ring = |i: f32| {
            let angle = i * std::f32::consts::TAU / 32.;
            Vec3::new(angle.sin(), 0., angle.cos())
        };
        let disk = (0..32)
            .map(|i| [Vec3::ZERO, ring(i as f32), ring((i + 1) as f32)])
            .collect();
        add(
            "Contact",
            Shape::Mesh(disk),
            Vec3::new(SPAWN.x, 0.006, SPAWN.z),
            Vec3::new(0.34, 0.004, 0.34),
            Vec3::new(0.065, 0.1, 0.18),
        );
        add(
            "Shade",
            floor_shadows(Vec3::Y),
            Vec3::ZERO,
            Vec3::ONE,
            Vec3::new(0.046, 0.095, 0.17),
        );
        for x in -4..4 {
            for z in -3..3 {
                let shade = if (x + z) % 2 == 0 { 1. } else { 0.88 };
                add(
                    "Tile",
                    Shape::Plane,
                    Vec3::new(x as f32 + 0.5, 0.001, z as f32 + 0.5),
                    Vec3::new(0.49, 1., 0.49),
                    Vec3::new(0.16, 0.27, 0.425) * shade,
                );
            }
        }
        for i in -1..=1 {
            add(
                "Goal stripe",
                Shape::Plane,
                GOAL + Vec3::new(0., 0.0015, i as f32 * 0.24),
                Vec3::new(0.38, 1., 0.045),
                Vec3::new(0.74, 1., 0.95),
            );
        }
        for b in SOLIDS {
            add("Platform", Shape::Cube, b.pos, b.half, b.tint);
        }
        let mut game = Self {
            scene: Scene {
                objects,
                camera: camera(),
                ..Default::default()
            },
            ball: Ball {
                pos: SPAWN,
                velocity: Vec3::ZERO,
                grounded: false,
            },
            previous: SPAWN,
            remainder: 0.,
            jump: false,
            paused: false,
            won: false,
            ticks: 0,
            azimuth: -42.,
            height: 48.,
            ambient: 0.38,
        };
        game.update_shade();
        game
    }
}
impl Playground {
    fn update_shade(&mut self) {
        let shape = floor_shadows(self.sun());
        self.scene.objects[3].shape = shape;
    }
    pub(super) fn sun(&self) -> Vec3 {
        let a = self.azimuth.to_radians();
        let h = self.height.to_radians();
        Vec3::new(a.sin() * h.cos(), h.sin(), a.cos() * h.cos())
    }

    fn restart(&mut self) {
        let mut fresh = Self::default();
        fresh.azimuth = self.azimuth;
        fresh.height = self.height;
        fresh.ambient = self.ambient;
        fresh.update_shade();
        *self = fresh;
    }

    fn advance(&mut self, seconds: f64, dir: Vec3, jump: bool) {
        if self.paused || self.won {
            return;
        }
        self.jump |= jump;
        // Drop long stalls on window moves, sleep and debugger pauses.
        self.remainder += seconds.clamp(0., 0.1);
        while self.remainder + 1e-12 >= DT {
            self.remainder -= DT;
            self.ticks += 1;
            self.previous = self.ball.pos;
            self.ball.step(dir, std::mem::take(&mut self.jump));
            if self.ball.pos.y < -3. {
                self.restart();
                return;
            }
            let p = (self.ball.pos - GOAL).abs();
            if p.x < 0.60 && p.z < 0.60 && self.ball.grounded && self.ball.pos.y < RADIUS + 0.02 {
                self.won = true;
                self.previous = self.ball.pos;
                break;
            }
        }
        let p = self
            .previous
            .lerp(self.ball.pos, (self.remainder / DT).clamp(0., 1.) as f32);
        self.scene.objects[0].pos = p;
        let mut floor = 0.;
        for b in SOLIDS {
            let d = (p - b.pos).abs();
            let top = b.pos.y + b.half.y;
            if d.x < b.half.x && d.z < b.half.z && top < p.y && top > floor {
                floor = top;
            }
        }
        let shadow = &mut self.scene.objects[2];
        shadow.pos = Vec3::new(p.x, floor + 0.006, p.z);
        let r = (RADIUS - 0.12 * (p.y - floor - RADIUS)).clamp(0.13, RADIUS);
        shadow.scale = Vec3::new(r, 0.004, r);
    }

    pub(super) fn panel(&mut self, ctx: &egui::Context) {
        use egui::Key;
        let old_sun = self.sun();
        egui::SidePanel::left("play settings")
            .exact_width(217.)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Copper hop");
                    ui.label("Jump the lavender walls and land on the striped mint pad.");
                    ui.horizontal(|ui| {
                        if ui
                            .button(if self.paused { "Resume" } else { "Pause" })
                            .clicked()
                        {
                            self.paused = !self.paused;
                        }
                        if ui.button("Restart").clicked() {
                            self.restart();
                        }
                    });
                    ui.label("WASD or arrows to move · Space to jump");
                    if self.won {
                        ui.colored_label(
                            egui::Color32::LIGHT_GREEN,
                            format!("Finished in {:.2} s", self.ticks as f64 * DT),
                        );
                    } else {
                        ui.label(format!("Time   {:.2} s", self.ticks as f64 * DT));
                    }
                    ui.separator();
                    ui.heading("Sunlight");
                    ui.label("Direction");
                    ui.add(egui::Slider::new(&mut self.azimuth, -180.0..=180.0).suffix("°"));
                    ui.label("Elevation");
                    ui.add(egui::Slider::new(&mut self.height, 5.0..=90.0).suffix("°"));
                    ui.label("Ambient");
                    ui.add(egui::Slider::new(&mut self.ambient, 0.1..=1.0));
                    ui.horizontal(|ui| {
                        if ui.button("Reset light").clicked() {
                            self.azimuth = -42.;
                            self.height = 48.;
                            self.ambient = 0.38;
                        }
                        if ui.button("Reset view").clicked() {
                            self.scene.camera = camera();
                        }
                    });
                });
            });
        if old_sun != self.sun() {
            self.update_shade();
        }
        if !ctx.input(|i| i.focused) {
            self.paused = true;
        }
        let (dir, jump, elapsed) = ctx.input(|i| {
            let held = |a, b| {
                if i.key_down(a) || i.key_down(b) {
                    1.
                } else {
                    0.
                }
            };
            (
                Vec3::new(
                    held(Key::D, Key::ArrowRight) - held(Key::A, Key::ArrowLeft),
                    0.,
                    held(Key::S, Key::ArrowDown) - held(Key::W, Key::ArrowUp),
                ),
                i.key_pressed(Key::Space),
                i.unstable_dt as f64,
            )
        });
        if !self.paused && !self.won {
            let direction = glam::Quat::from_rotation_y(self.scene.camera.yaw) * dir;
            self.advance(elapsed, direction, jump);
            ctx.request_repaint_after(std::time::Duration::from_millis(8));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(hz: u32) -> Playground {
        let mut p = Playground::default();
        for step in 0..hz * 2 {
            p.advance(
                1. / hz as f64,
                if step < hz / 2 { Vec3::X } else { Vec3::ZERO },
                step == hz / 2,
            );
        }
        p
    }
    #[test]
    fn physics_matches_at_30_60_and_144_hz() {
        let a = run(30);
        assert_eq!(a.ticks, 240);
        assert!(a.ball.grounded);
        for hz in [60, 144] {
            let b = run(hz);
            assert_eq!(a.ticks, b.ticks);
            assert!(a.ball.pos.abs_diff_eq(b.ball.pos, 1e-5));
            assert!(a.ball.velocity.abs_diff_eq(b.ball.velocity, 1e-5));
        }
    }
    #[test]
    fn physics_blocks_wall_jumps_once_and_drops_stalls() {
        let mut p = Playground::default();
        p.advance(5., Vec3::ZERO, false);
        assert_eq!(p.ticks, 12);
        for _ in 0..100 {
            p.advance(DT, -Vec3::Z, false);
        }
        assert!(p.ball.grounded);
        assert!((p.ball.pos.z - 0.83).abs() < 0.002);
        p.advance(DT / 2., -Vec3::Z, true);
        p.advance(DT / 2., -Vec3::Z, false);
        assert!(p.ball.velocity.y > 5.);
        let speed = p.ball.velocity.y;
        p.advance(DT, -Vec3::Z, true);
        assert!(p.ball.velocity.y < speed);
        for _ in 0..110 {
            p.advance(DT, -Vec3::Z, false);
        }
        assert!(p.ball.pos.z < 0.);
        p.paused = true;
        let pos = p.ball.pos;
        p.advance(1., Vec3::X, true);
        assert_eq!(pos, p.ball.pos);
        p.restart();
        assert_eq!(p.ball.pos, SPAWN);
        assert_eq!(p.ticks, 0);
    }
    #[test]
    fn physics_can_reach_goal_by_steering_and_jumping() {
        let mut p = Playground::default();
        for _ in 0..142 {
            p.advance(DT, Vec3::X, false);
        }
        for _ in 0..12 {
            p.advance(DT, -Vec3::Z, false);
        }
        for i in 0..140 {
            p.advance(DT, -Vec3::Z, i == 0);
        }
        assert!(p.won, "ended at {:?}", p.ball.pos);
        let ticks = p.ticks;
        p.advance(0.1, Vec3::X, true);
        assert_eq!(p.ticks, ticks);
    }
    #[test]
    fn shadow_faces_share_an_upward_normal_after_rotating_the_sun() {
        for angle in [-180., -90., -42., 0., 90., 180.] {
            let mut game = Playground::default();
            game.azimuth = angle;
            game.update_shade();
            for [a, b, c] in game.scene.objects[3].triangles() {
                assert!((b - a).cross(c - a).y >= 0.);
            }
        }
    }

    #[test]
    fn lighting_changes_color_without_changing_geometry_or_simulation() {
        let mut p = Playground::default();
        let m = p.scene.camera.matrix(1.5);
        let before = p.scene.lit_vertices(m, p.sun(), p.ambient);
        p.azimuth += 180.;
        assert!(p.sun().is_normalized());
        let after = p.scene.lit_vertices(m, p.sun(), p.ambient);
        assert_ne!(before, after);
        for (a, b) in before.iter().zip(&after) {
            assert_eq!(a[..4], b[..4]);
        }
        let flat = p.scene.lit_vertices(m, p.sun(), 1.);
        assert_eq!(flat, p.scene.lit_vertices(m, Vec3::Y, 1.));
        assert_eq!(p.ticks, 0);
    }
}
