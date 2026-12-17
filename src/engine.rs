//src/engine.rs
use crate::level::{Level, LevelId};

/// Simulation tick rate.
pub const TICK: f32 = 1.0 / 60.0;

/// Max simulated dt per step (lag-spike clamp).
const MAX_STEP_DT: f32 = 0.05;

// --- Trail (implementation, not feel) ---
const TRAIL_CAPACITY: usize = 10;
const TRAIL_INITIAL_ALPHA: f32 = 0.45;
const TRAIL_FADE: f32 = 0.85;

// --- Feel tunables (will move to MovementParams during live-tuning step) ---
const JUMP_BUFFER_DURATION: f32 = 0.12;
const DASH_DURATION: f32 = 0.14;
const DASH_COOLDOWN: f32 = 0.45;
const WALL_FRICTION: f32 = 60.0;

pub const PLAYER_W: f32 = 28.0;
pub const PLAYER_H: f32 = 36.0;

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovementModel {
    /// Accelerate toward move_dir * move_speed. Terminal velocity = move_speed.
    /// Hollow Knight, Ghostrunner, Realistic Momentum.
    TargetVelocity,
    /// Constant force per tick, drag bleeds it off. Terminal = move_force / drag.
    /// N+ family: momentum-heavy, but you can still steer in the air.
    ForceDrag,
}

impl MovementModel {
    pub fn name(self) -> &'static str {
        match self {
            Self::TargetVelocity => "Target Velocity",
            Self::ForceDrag => "Force + Drag",
        }
    }
}

#[derive(Clone, Debug)]
pub struct MovementParams {
    pub model: MovementModel,

    // TargetVelocity only
    pub move_speed: f32,
    pub ground_accel: f32,
    pub air_control: f32,

    // ForceDrag only
    pub move_force: f32,   // px/s² added to vx while direction held
    pub drag_surface: f32, // 1/s, horizontal; vertical uses drag * 0.5
    pub drag_air: f32,     // 1/s, horizontal; vertical uses drag * 0.5

    // Shared
    pub gravity: f32,
    pub fall_gravity_mult: f32, // 1.0 = symmetric; 2.0 = N+ fall speed
    pub jump_force: f32,
    pub jump_cut: f32,
    pub coyote_time: f32,
    pub dash_speed: f32, // 0.0 disables dash for this preset
    pub world_time_scale: f32,
    pub wall_friction: f32,
}

impl MovementParams {
    pub fn hollow_knight() -> Self {
        Self {
            model: MovementModel::TargetVelocity,

            move_speed: 420.0,
            ground_accel: 5500.0,
            air_control: 0.90,
            gravity: 2300.0,
            jump_force: 750.0,
            jump_cut: 0.40,
            coyote_time: 0.12,
            dash_speed: 950.0,
            world_time_scale: 1.0,

            // ForceDrag
            move_force: 0.0,
            drag_surface: 0.0,
            drag_air: 0.0,

            //shared
            fall_gravity_mult: 2.0,
            wall_friction: 0.0,
        }
    }

    pub fn realistic_momentum() -> Self {
        Self {
            model: MovementModel::TargetVelocity,

            move_speed: 480.0,
            ground_accel: 650.0,
            air_control: 0.12,
            gravity: 1500.0,
            jump_force: 620.0,
            jump_cut: 0.95,
            coyote_time: 0.0,
            dash_speed: 750.0,
            world_time_scale: 1.0,

            // ForceDrag
            move_force: 0.0,
            drag_surface: 0.0,
            drag_air: 0.0,

            //shared
            fall_gravity_mult: 2.0,
            wall_friction: 0.0,
        }
    }

    pub fn ghostrunner() -> Self {
        Self {
            model: MovementModel::TargetVelocity,

            move_speed: 680.0,
            ground_accel: 7500.0,
            air_control: 1.0,
            gravity: 2600.0,
            jump_force: 820.0,
            jump_cut: 0.50,
            coyote_time: 0.15,
            dash_speed: 1200.0,
            world_time_scale: 1.0,

            move_force: 0.0,
            drag_surface: 0.0,
            drag_air: 0.0,
            wall_friction: 0.0,

            fall_gravity_mult: 2.0,
        }
    }

    pub fn n_plus() -> Self {
        Self {
            model: MovementModel::ForceDrag,

            // TargetVelocity fields, unused here
            move_speed: 0.0,
            ground_accel: 0.0,
            air_control: 1.0,

            // ForceDrag
            move_force: 2500.0,
            drag_surface: 4.0,
            drag_air: 2.0,

            // Shared
            gravity: 1800.0,
            fall_gravity_mult: 2.0, // falling terminal ≈ 1800 px/s
            jump_force: 1100.0,     // additive impulse
            jump_cut: 1.0,          // clone has no jump cut
            coyote_time: 0.0,       // unforgiving
            dash_speed: 0.0,        // no dash
            world_time_scale: 1.0,
            wall_friction: WALL_FRICTION,
        }
    }

    /// Horizontal terminal on the ground. TV → move_speed; FD → move_force / drag_surface.
    pub fn terminal_vx_surface(&self) -> Option<f32> {
        match self.model {
            MovementModel::TargetVelocity => Some(self.move_speed),
            MovementModel::ForceDrag if self.drag_surface > 0.0 => {
                Some(self.move_force / self.drag_surface)
            }
            _ => None,
        }
    }

    /// Horizontal terminal in the air.
    pub fn terminal_vx_air(&self) -> Option<f32> {
        match self.model {
            MovementModel::TargetVelocity => Some(self.move_speed),
            MovementModel::ForceDrag if self.drag_air > 0.0 => {
                Some(self.move_force / self.drag_air)
            }
            _ => None,
        }
    }

    /// Falling terminal in the air (doesn't make sense on the ground — vy is zeroed there).
    pub fn terminal_fall_vy(&self) -> Option<f32> {
        match self.model {
            MovementModel::ForceDrag if self.drag_air > 0.0 => {
                Some(self.gravity * self.fall_gravity_mult / self.drag_air)
            }
            _ => None,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct InputState {
    pub left: bool,
    pub right: bool,
    pub slow_mo_held: bool,
}

pub struct Player {
    pub bounds: Rect,
    pub prev_x: f32,
    pub prev_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub grounded: bool,
    pub coyote_timer: f32,
    pub jump_buffer: f32,
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub facing: f32,
    pub trail: Vec<(f32, f32, f32)>, // (x, y, alpha)
    pub touching_wall: bool,
    pub wall_dir: f32,
}

impl Player {
    pub fn render_bounds(&self, alpha: f32) -> Rect {
        Rect {
            x: self.prev_x + (self.bounds.x - self.prev_x) * alpha,
            y: self.prev_y + (self.bounds.y - self.prev_y) * alpha,
            w: self.bounds.w,
            h: self.bounds.h,
        }
    }
    pub fn new(spawn_x: f32, spawn_y: f32) -> Self {
        Self {
            bounds: Rect::new(spawn_x, spawn_y, PLAYER_W, PLAYER_H),
            prev_x: spawn_x,
            prev_y: spawn_y,
            vx: 0.0,
            vy: 0.0,
            grounded: false,
            coyote_timer: 0.0,
            jump_buffer: 0.0,
            dash_timer: 0.0,
            dash_cooldown: 0.0,
            facing: 1.0,
            trail: Vec::with_capacity(TRAIL_CAPACITY + 1),
            touching_wall: false,
            wall_dir: 1.0,
        }
    }
}

pub struct HazardOrb {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub vx: f32,
    pub min_x: f32,
    pub max_x: f32,
}

pub struct GameEngine {
    pub params: MovementParams,
    pub input: InputState,
    pub player: Player,
    pub level: Level, // <-- Layout lives here now
    pub level_id: LevelId,
    pub gravity_dir: f32,
    pub world_frozen: bool,
}

impl GameEngine {
    pub fn new(id: LevelId) -> Self {
        let level = id.build();
        let (sx, sy) = level.player_spawn;
        Self {
            params: MovementParams::n_plus(),
            input: InputState::default(),
            player: Player::new(sx, sy),
            level, // <-- Pass in the layout
            level_id: id,
            gravity_dir: 1.0,
            world_frozen: false,
        }
    }

    pub fn respawn(&mut self) {
        let (sx, sy) = self.level.player_spawn;

        self.player.bounds = Rect::new(sx, sy, self.player.bounds.w, self.player.bounds.h);
        self.player = Player::new(sx, sy);
        // params, input, gravity_dir, world_frozen: untouched
    }

    pub fn next_level(&mut self) {
        self.load_level(self.level_id.next());
    }

    pub fn load_level(&mut self, id: LevelId) {
        self.level_id = id;
        self.level = id.build();
        self.respawn();
    }

    pub fn effective_world_scale(&self) -> f32 {
        if self.world_frozen {
            0.0
        } else if self.input.slow_mo_held {
            0.15
        } else {
            self.params.world_time_scale
        }
    }

    pub fn step(&mut self, raw_dt: f32) {
        self.player.prev_x = self.player.bounds.x;
        self.player.prev_y = self.player.bounds.y;
        let dt = raw_dt.min(MAX_STEP_DT);
        let world_dt = dt * self.effective_world_scale();

        self.update_player(dt);
        self.update_world(world_dt);
    }

    pub fn queue_jump(&mut self) {
        self.player.jump_buffer = JUMP_BUFFER_DURATION;
    }

    pub fn release_jump(&mut self) {
        let moving_up_relative_to_grav = (self.gravity_dir > 0.0 && self.player.vy < 0.0)
            || (self.gravity_dir < 0.0 && self.player.vy > 0.0);
        if moving_up_relative_to_grav {
            self.player.vy *= self.params.jump_cut;
        }
    }

    pub fn trigger_dash(&mut self) {
        if self.player.dash_cooldown <= 0.0 && self.params.dash_speed > 0.0 {
            self.player.dash_timer = DASH_DURATION;
            self.player.dash_cooldown = DASH_COOLDOWN;
            self.player.vy = 0.0;
            self.player.vx = self.player.facing * self.params.dash_speed;
        }
    }

    pub fn toggle_gravity(&mut self) {
        self.gravity_dir *= -1.0;
    }

    pub fn toggle_freeze(&mut self) {
        self.world_frozen = !self.world_frozen;
    }

    fn update_player(&mut self, dt: f32) {
        let move_dir = (self.input.right as i8 - self.input.left as i8) as f32;
        if move_dir != 0.0 {
            self.player.facing = move_dir;
        }

        self.player.dash_cooldown = (self.player.dash_cooldown - dt).max(0.0);
        self.player.coyote_timer = (self.player.coyote_timer - dt).max(0.0);
        self.player.jump_buffer = (self.player.jump_buffer - dt).max(0.0);

        if self.player.dash_timer > 0.0 {
            self.player.dash_timer -= dt;
        } else {
            match self.params.model {
                MovementModel::TargetVelocity => {
                    let accel = if self.player.grounded {
                        self.params.ground_accel
                    } else {
                        self.params.ground_accel * self.params.air_control
                    };
                    let target_vx = move_dir * self.params.move_speed;
                    if self.player.vx < target_vx {
                        self.player.vx = (self.player.vx + accel * dt).min(target_vx);
                    } else if self.player.vx > target_vx {
                        self.player.vx = (self.player.vx - accel * dt).max(target_vx);
                    }
                }
                MovementModel::ForceDrag => {
                    self.player.vx += move_dir * self.params.move_force * dt;
                    let drag = if self.player.grounded {
                        self.params.drag_surface
                    } else {
                        self.params.drag_air
                    };
                    self.player.vx -= drag * self.player.vx * dt;
                    self.player.vy -= drag * self.player.vy * dt;
                }
            }

            // Gravity, shared; fall multiplier applies to both models
            let falling = (self.player.vy * self.gravity_dir) > 0.0;
            let grav_mult = if falling {
                self.params.fall_gravity_mult
            } else {
                1.0
            };
            self.player.vy += self.params.gravity * grav_mult * self.gravity_dir * dt;
        }

        if self.player.jump_buffer > 0.0 && (self.player.grounded || self.player.coyote_timer > 0.0)
        {
            match self.params.model {
                MovementModel::TargetVelocity => {
                    self.player.vy = -self.params.jump_force * self.gravity_dir;
                }
                MovementModel::ForceDrag => {
                    // N+: impulse is *added* to existing velocity (groundNormal * JUMP_FORCE)
                    self.player.vy += -self.params.jump_force * self.gravity_dir;
                }
            }
            self.player.grounded = false;
            self.player.coyote_timer = 0.0;
            self.player.jump_buffer = 0.0;
        }

        // X Axis Move & Collide
        self.player.touching_wall = false;
        self.player.bounds.x += self.player.vx * dt;
        for plat in &self.level.platforms {
            if self.player.bounds.intersects(plat) {
                if self.player.vx > 0.0 {
                    self.player.bounds.x = plat.x - self.player.bounds.w;
                    self.player.wall_dir = 1.0;
                } else if self.player.vx < 0.0 {
                    self.player.bounds.x = plat.x + plat.w;
                    self.player.wall_dir = -1.0;
                }
                self.player.vx = 0.0;
                self.player.touching_wall = true;
            }
        }

        if self.player.touching_wall && self.player.vy * self.gravity_dir > 0.0 {
            let decay = (-self.params.wall_friction * dt).exp();
            self.player.vx *= decay;
            self.player.vy *= decay;
        }

        // Y Axis Move & Collide
        self.player.grounded = false;
        self.player.bounds.y += self.player.vy * dt;
        for plat in &self.level.platforms {
            if self.player.bounds.intersects(plat) {
                if self.player.vy > 0.0 {
                    //going up
                    self.player.bounds.y = plat.y - self.player.bounds.h;
                    if self.gravity_dir > 0.0 {
                        //gravity wants you down
                        self.player.grounded = true;
                        self.player.coyote_timer = self.params.coyote_time;
                    }
                } else if self.player.vy < 0.0 {
                    //going down
                    self.player.bounds.y = plat.y + plat.h;
                    if self.gravity_dir < 0.0 {
                        //gravity wants you up
                        self.player.grounded = true;
                        self.player.coyote_timer = self.params.coyote_time;
                    }
                }
                self.player.vy = 0.0;
            }
        }

        // Trail update
        self.player.trail.push((
            self.player.bounds.x,
            self.player.bounds.y,
            TRAIL_INITIAL_ALPHA,
        ));
        if self.player.trail.len() > TRAIL_CAPACITY {
            self.player.trail.remove(0);
        }
        for t in &mut self.player.trail {
            t.2 *= TRAIL_FADE;
        }
    }

    fn update_world(&mut self, world_dt: f32) {
        if world_dt <= 0.0 {
            return;
        }
        for orb in &mut self.level.orbs {
            orb.x += orb.vx * world_dt;
            if orb.x - orb.radius < orb.min_x {
                orb.x = orb.min_x + orb.radius;
                orb.vx *= -1.0;
            }
            if orb.x + orb.radius > orb.max_x {
                orb.x = orb.max_x - orb.radius;
                orb.vx *= -1.0;
            }
        }
    }
}
