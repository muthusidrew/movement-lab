// src/level.rs
use crate::engine::Rect;

pub const ARENA_W: f32 = 820.0;
pub const ARENA_H: f32 = 500.0;

pub struct HazardOrb {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub vx: f32,
    pub min_x: f32,
    pub max_x: f32,
}

pub struct Level {
    pub width: f32,
    pub height: f32,
    pub player_spawn: (f32, f32),
    pub platforms: Vec<Rect>,
    pub orbs: Vec<HazardOrb>,
}

impl Level {
    pub fn default_arena() -> Self {
        Self {
            width: ARENA_W,
            height: ARENA_H,
            player_spawn: (120.0, 380.0),
            platforms: vec![
                Rect::new(0.0, 460.0, 820.0, 40.0), // Floor
                Rect::new(0.0, 0.0, 820.0, 30.0),   // Ceiling
                Rect::new(0.0, 0.0, 24.0, 500.0),   // Left Wall
                Rect::new(796.0, 0.0, 24.0, 500.0), // Right Wall
                Rect::new(150.0, 350.0, 160.0, 18.0),
                Rect::new(420.0, 280.0, 180.0, 18.0),
                Rect::new(180.0, 180.0, 170.0, 18.0),
                Rect::new(540.0, 150.0, 160.0, 18.0),
            ],
            orbs: vec![
                HazardOrb {
                    x: 350.0,
                    y: 420.0,
                    radius: 12.0,
                    vx: 220.0,
                    min_x: 120.0,
                    max_x: 700.0,
                },
                HazardOrb {
                    x: 500.0,
                    y: 245.0,
                    radius: 12.0,
                    vx: -180.0,
                    min_x: 430.0,
                    max_x: 590.0,
                },
                HazardOrb {
                    x: 260.0,
                    y: 145.0,
                    radius: 12.0,
                    vx: 160.0,
                    min_x: 190.0,
                    max_x: 340.0,
                },
            ],
        }
    }

    pub fn open_void() -> Self {
        Self {
            width: ARENA_W,
            height: ARENA_H,
            player_spawn: (400.0, 250.0),
            platforms: vec![
                Rect::new(0.0, 460.0, 820.0, 40.0),
                Rect::new(0.0, 0.0, 820.0, 30.0),
                Rect::new(0.0, 0.0, 24.0, 500.0),
                Rect::new(796.0, 0.0, 24.0, 500.0),
            ],
            orbs: vec![], // No hazards in the void
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum LevelId {
    DefaultArena,
    OpenVoid,
}

impl LevelId {
    pub const ALL: &[LevelId] = &[LevelId::DefaultArena, LevelId::OpenVoid];

    pub fn next(self) -> Self {
        match self {
            Self::DefaultArena => Self::OpenVoid,
            Self::OpenVoid => Self::DefaultArena,
        }
    }

    pub fn build(self) -> Level {
        match self {
            Self::DefaultArena => Level::default_arena(),
            Self::OpenVoid => Level::open_void(),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::DefaultArena => "Default Arena",
            Self::OpenVoid => "Open Void",
        }
    }
}
