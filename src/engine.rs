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

// --- Feel tunables that stay global (per-preset values in MovementParams) ---
const JUMP_BUFFER_DURATION: f32 = 0.12;
/// Duration of the visual dash flash. Dash is an instantaneous impulse — this
/// just controls how long the player renders yellow after pressing Shift.
const DASH_VISUAL_DURATION: f32 = 0.14;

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

#[derive(Clone, Debug)]
pub struct MovementParams {
    // Horizontal (ForceDrag model)
    pub move_force: f32,   // px/s² added to vx while direction held
    pub drag_surface: f32, // 1/s, applied to vx + vy while grounded
    pub drag_air: f32,     // 1/s, applied to vx + vy while airborne

    // Vertical
    pub gravity: f32,
    pub fall_gravity_mult: f32, // 1.0 = symmetric; 2.0 = N+ fall speed
    pub jump_force: f32,        // additive impulse
    pub jump_cut: f32,          // 1.0 = no cut on release
    pub coyote_time: f32,       // 0.0 = unforgiving

    // Dash — instantaneous horizontal impulse, momentum preserved by drag
    pub dash_impulse: f32, // px/s added to vx in facing direction; 0 = disabled
    pub dash_cooldown: f32, // seconds until next dash allowed

    // Wall
    pub wall_friction: f32, // 1/s, applied while pressing into wall + falling

    // Time
    pub world_time_scale: f32,
}

impl MovementParams {
    pub fn n_plus() -> Self {
        Self {
            move_force: 2500.0,
            drag_surface: 4.0,
            drag_air: 2.0,

            gravity: 1800.0,
            fall_gravity_mult: 2.0,
            jump_force: 1100.0,
            jump_cut: 1.0,
            coyote_time: 0.0,

            dash_impulse: 1500.0,
            dash_cooldown: 0.45,

            wall_friction: 60.0,
            world_time_scale: 1.0,
        }
    }

    /// Horizontal terminal on the ground.
    pub fn terminal_vx_surface(&self) -> Option<f32> {
        (self.drag_surface > 0.0).then(|| self.move_force / self.drag_surface)
    }

    /// Horizontal terminal in the air.
    pub fn terminal_vx_air(&self) -> Option<f32> {
        (self.drag_air > 0.0).then(|| self.move_force / self.drag_air)
    }

    /// Falling terminal in the air.
    pub fn terminal_fall_vy(&self) -> Option<f32> {
        (self.drag_air > 0.0).then(|| self.gravity * self.fall_gravity_mult / self.drag_air)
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
    /// Visual-only dash flash. Decrements each tick; does NOT affect physics.
    pub dash_timer: f32,
    pub dash_cooldown: f32,
    pub facing: f32,
    pub trail: Vec<(f32, f32, f32)>, // (x, y, alpha)
    pub touching_wall: bool,
    pub wall_dir: f32, // -1 = wall on left, +1 = wall on right, 0 = none
}

impl Player {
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
            wall_dir: 0.0,
        }
    }

    pub fn render_bounds(&self, alpha: f32) -> Rect {
        Rect {
            x: self.prev_x + (self.bounds.x - self.prev_x) * alpha,
            y: self.prev_y + (self.bounds.y - self.prev_y) * alpha,
            w: self.bounds.w,
            h: self.bounds.h,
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
    pub level: Level,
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
            level,
            level_id: id,
            gravity_dir: 1.0,
            world_frozen: false,
        }
    }

    pub fn respawn(&mut self) {
        let (sx, sy) = self.level.player_spawn;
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

    /// Dash = an impulse in the facing direction. Drag (surface or air) bleeds
    /// it back toward terminal. Chained dashes stack velocity up to a bounded
    /// fixed point (see comment on MovementParams::n_plus()).
    pub fn trigger_dash(&mut self) {
        if self.player.dash_cooldown <= 0.0 && self.params.dash_impulse > 0.0 {
            self.player.dash_cooldown = self.params.dash_cooldown;
            self.player.vx += self.player.facing * self.params.dash_impulse;
            self.player.dash_timer = DASH_VISUAL_DURATION;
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
        self.player.dash_timer = (self.player.dash_timer - dt).max(0.0); // visual only

        // Horizontal — ForceDrag
        self.player.vx += move_dir * self.params.move_force * dt;
        let drag = if self.player.grounded {
            self.params.drag_surface
        } else {
            self.params.drag_air
        };
        self.player.vx -= drag * self.player.vx * dt;
        self.player.vy -= drag * self.player.vy * dt;

        // Gravity (asymmetric — falling uses fall_gravity_mult)
        let falling = (self.player.vy * self.gravity_dir) > 0.0;
        let grav_mult = if falling {
            self.params.fall_gravity_mult
        } else {
            1.0
        };
        self.player.vy += self.params.gravity * grav_mult * self.gravity_dir * dt;

        // Jump — additive impulse for ForceDrag
        if self.player.jump_buffer > 0.0 && (self.player.grounded || self.player.coyote_timer > 0.0)
        {
            self.player.vy += -self.params.jump_force * self.gravity_dir;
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

        // Wall friction — only while pressing into a wall AND falling (relative to gravity)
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
                    // moving DOWN in world coords → landing on platform top
                    self.player.bounds.y = plat.y - self.player.bounds.h;
                    if self.gravity_dir > 0.0 {
                        self.player.grounded = true;
                        self.player.coyote_timer = self.params.coyote_time;
                    }
                } else if self.player.vy < 0.0 {
                    // moving UP → hitting platform bottom (ceiling)
                    self.player.bounds.y = plat.y + plat.h;
                    if self.gravity_dir < 0.0 {
                        self.player.grounded = true;
                        self.player.coyote_timer = self.params.coyote_time;
                    }
                }
                self.player.vy = 0.0;
            }
        }

        // Trail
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
