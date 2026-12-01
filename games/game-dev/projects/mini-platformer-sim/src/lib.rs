//! Mini platformer sim — fixed timestep + action mapping + Verlet + AABB ground resolve.
//! Host-only (no GPU / window).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    A,
    D,
    Space,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    MoveLeft,
    MoveRight,
    Jump,
}

pub fn default_map() -> Vec<(KeyCode, Action)> {
    vec![
        (KeyCode::A, Action::MoveLeft),
        (KeyCode::D, Action::MoveRight),
        (KeyCode::Space, Action::Jump),
    ]
}

pub fn action_for(map: &[(KeyCode, Action)], key: KeyCode) -> Option<Action> {
    map.iter().find(|(k, _)| *k == key).map(|(_, a)| *a)
}

/// Fixed timestep with spiral-of-death clamp.
#[derive(Debug, Clone)]
pub struct FixedTimestep {
    pub dt: f64,
    pub accumulator: f64,
    pub max_frame_delta: f64,
    pub max_steps: u32,
}

impl FixedTimestep {
    pub fn new(dt: f64, max_frame_delta: f64, max_steps: u32) -> Self {
        Self {
            dt,
            accumulator: 0.0,
            max_frame_delta,
            max_steps,
        }
    }

    /// Returns `(steps_to_run, frame_was_clamped)`.
    pub fn tick(&mut self, mut frame_delta: f64) -> (u32, bool) {
        let clamped = frame_delta > self.max_frame_delta;
        if clamped {
            frame_delta = self.max_frame_delta;
        }
        self.accumulator += frame_delta;
        let mut steps = 0u32;
        while self.accumulator >= self.dt && steps < self.max_steps {
            self.accumulator -= self.dt;
            steps += 1;
        }
        if steps == self.max_steps && self.accumulator >= self.dt {
            self.accumulator = self.accumulator.min(self.dt);
        }
        (steps, clamped)
    }

    pub fn alpha(&self) -> f64 {
        if self.dt <= 0.0 {
            0.0
        } else {
            self.accumulator / self.dt
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl Aabb {
    pub fn from_center_size(cx: f32, cy: f32, w: f32, h: f32) -> Self {
        let hx = w * 0.5;
        let hy = h * 0.5;
        Self {
            min_x: cx - hx,
            min_y: cy - hy,
            max_x: cx + hx,
            max_y: cy + hy,
        }
    }

    pub fn overlaps(self, o: Self) -> bool {
        self.min_x <= o.max_x
            && self.max_x >= o.min_x
            && self.min_y <= o.max_y
            && self.max_y >= o.min_y
    }

    /// How far `self` has sunk below `ground`'s top face (positive → push up).
    pub fn ground_penetration(self, ground: Self) -> Option<f32> {
        if !self.overlaps(ground) {
            return None;
        }
        let pen = ground.max_y - self.min_y;
        if pen > 0.0 {
            Some(pen)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
}

pub fn verlet_step(p: &mut Particle, ax: f32, ay: f32, dt: f32) {
    let nx = p.x + (p.x - p.prev_x) + ax * dt * dt;
    let ny = p.y + (p.y - p.prev_y) + ay * dt * dt;
    p.prev_x = p.x;
    p.prev_y = p.y;
    p.x = nx;
    p.y = ny;
}

#[derive(Debug, Clone)]
pub struct Player {
    pub body: Particle,
    pub half_w: f32,
    pub half_h: f32,
    pub on_ground: bool,
    pub move_speed: f32,
    pub jump_impulse: f32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            body: Particle {
                x,
                y,
                prev_x: x,
                prev_y: y,
            },
            half_w: 0.5,
            half_h: 0.5,
            on_ground: false,
            move_speed: 4.0,
            jump_impulse: 8.0,
        }
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::from_center_size(self.body.x, self.body.y, self.half_w * 2.0, self.half_h * 2.0)
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub player: Player,
    pub ground: Aabb,
    pub gravity: f32,
    pub clock: FixedTimestep,
    map: Vec<(KeyCode, Action)>,
}

impl World {
    pub fn new() -> Self {
        Self {
            player: Player::new(0.0, 2.0),
            ground: Aabb {
                min_x: -10.0,
                min_y: 0.0,
                max_x: 10.0,
                max_y: 0.5,
            },
            gravity: -20.0,
            clock: FixedTimestep::new(1.0 / 60.0, 0.05, 8),
            map: default_map(),
        }
    }

    /// Apply one-frame raw keys into horizontal intent + optional jump.
    pub fn apply_input(&mut self, keys: &[KeyCode]) {
        let mut dx = 0.0f32;
        let mut jump = false;
        for k in keys {
            match action_for(&self.map, *k) {
                Some(Action::MoveLeft) => dx -= 1.0,
                Some(Action::MoveRight) => dx += 1.0,
                Some(Action::Jump) => jump = true,
                None => {}
            }
        }
        // Set velocity via previous position (Verlet): v ≈ pos - prev.
        let target_vx = dx * self.player.move_speed * self.clock.dt as f32;
        self.player.body.prev_x = self.player.body.x - target_vx;
        if jump && self.player.on_ground {
            let vy = self.player.jump_impulse * self.clock.dt as f32;
            self.player.body.prev_y = self.player.body.y - vy;
            self.player.on_ground = false;
        }
    }

    pub fn step_physics(&mut self) {
        let dt = self.clock.dt as f32;
        verlet_step(&mut self.player.body, 0.0, self.gravity, dt);
        self.resolve_ground();
    }

    fn resolve_ground(&mut self) {
        let horiz_ok = self.player.aabb().min_x <= self.ground.max_x
            && self.player.aabb().max_x >= self.ground.min_x;
        if !horiz_ok {
            self.player.on_ground = false;
            return;
        }
        let box_p = self.player.aabb();
        // Prefer AABB penetration; also snap if feet crossed the ground top (anti-tunnel).
        let feet = self.player.body.y - self.player.half_h;
        let sunk = feet < self.ground.max_y;
        if let Some(pen) = box_p.ground_penetration(self.ground) {
            self.player.body.y += pen;
            self.player.body.prev_y = self.player.body.y;
            self.player.on_ground = true;
        } else if sunk {
            self.player.body.y = self.ground.max_y + self.player.half_h;
            self.player.body.prev_y = self.player.body.y;
            self.player.on_ground = true;
        } else {
            let near_top = (feet - self.ground.max_y).abs() <= 0.02;
            let still = (self.player.body.y - self.player.body.prev_y).abs() < 1e-3;
            self.player.on_ground = near_top && still;
        }
    }

    /// Advance simulation for one wall-clock frame.
    pub fn frame(&mut self, frame_delta: f64, keys: &[KeyCode]) -> u32 {
        self.apply_input(keys);
        let (steps, _) = self.clock.tick(frame_delta);
        for _ in 0..steps {
            self.step_physics();
        }
        steps
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spiral_clamp_limits_steps() {
        let mut ft = FixedTimestep::new(0.016, 0.05, 4);
        let (steps, clamped) = ft.tick(1.0);
        assert!(clamped);
        assert!(steps <= 4);
    }

    #[test]
    fn action_map_drives_move_and_jump() {
        let m = default_map();
        assert_eq!(action_for(&m, KeyCode::A), Some(Action::MoveLeft));
        assert_eq!(action_for(&m, KeyCode::D), Some(Action::MoveRight));
        assert_eq!(action_for(&m, KeyCode::Space), Some(Action::Jump));
    }

    #[test]
    fn aabb_overlap_and_ground_resolve() {
        let player = Aabb::from_center_size(0.0, 0.4, 1.0, 1.0);
        let ground = Aabb {
            min_x: -5.0,
            min_y: 0.0,
            max_x: 5.0,
            max_y: 0.5,
        };
        assert!(player.overlaps(ground));
        let pen = player.ground_penetration(ground).unwrap();
        assert!(pen > 0.0);
        // After push-up, feet should sit on ground.max_y.
        let resolved_min_y = player.min_y + pen;
        assert!((resolved_min_y - ground.max_y).abs() < 1e-5);
    }

    #[test]
    fn falling_player_lands_on_ground() {
        let mut world = World::new();
        world.player.body.y = 3.0;
        world.player.body.prev_y = 3.0;
        world.player.on_ground = false;
        // Simulate several fixed steps with gravity.
        for _ in 0..180 {
            world.step_physics();
        }
        assert!(world.player.on_ground);
        assert!((world.player.aabb().min_y - world.ground.max_y).abs() < 0.05);
        assert!(world.player.body.y < 3.0);
    }

    #[test]
    fn input_moves_horizontally() {
        let mut world = World::new();
        // Place resting on ground.
        world.player.body.y = 1.0;
        world.player.body.prev_y = 1.0;
        world.resolve_ground();
        let x0 = world.player.body.x;
        let steps = world.frame(1.0 / 60.0, &[KeyCode::D]);
        assert_eq!(steps, 1);
        assert!(world.player.body.x > x0);
    }

    #[test]
    fn jump_from_ground_leaves_surface() {
        let mut world = World::new();
        world.player.body.y = 1.0;
        world.player.body.prev_y = 1.0;
        world.resolve_ground();
        assert!(world.player.on_ground);
        let y0 = world.player.body.y;
        world.frame(1.0 / 60.0, &[KeyCode::Space]);
        // After jump impulse + physics, player rises off the surface.
        assert!(!world.player.on_ground);
        assert!(world.player.body.y > y0);
    }
}
