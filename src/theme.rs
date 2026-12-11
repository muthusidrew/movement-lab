// src/theme.rs
use macroquad::prelude::Color;

// Slate / sky / rose palette (Tailwind-derived). Macroquad's built-ins don't
// match these hues, so we define our own to keep the look stable.
const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

pub const LETTERBOX: Color = rgb(0x0f, 0x17, 0x2a); // slate-900 (bars)
pub const ARENA_BG: Color = rgb(0x1e, 0x29, 0x3b); // slate-800
pub const PLATFORM: Color = rgb(0x47, 0x55, 0x69); // slate-600
pub const SIDEBAR_BG: Color = rgb(0x1e, 0x29, 0x3b); // slate-800
pub const SIDEBAR_BORDER: Color = rgb(0x33, 0x41, 0x55); // slate-700

pub const ORB_ACTIVE: Color = rgb(0xf4, 0x3f, 0x5e); // rose-500
pub const ORB_FROZEN: Color = rgb(0x60, 0xa5, 0xfa); // blue-400

pub const PLAYER: Color = rgb(0x38, 0xbd, 0xf8); // sky-400
pub const PLAYER_DASHING: Color = rgb(0xfd, 0xe0, 0x47); // yellow-300
pub const PLAYER_EYE: Color = rgb(0x0f, 0x17, 0x2a); // slate-900

/// Trail uses the player color with per-point alpha.
pub fn trail_color(alpha: f32) -> Color {
    Color { a: alpha, ..PLAYER }
}
