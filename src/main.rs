// src/main.rs
mod engine;
mod level;
mod render;
mod theme;

use engine::{GameEngine, TICK};
use level::LevelId;
use macroquad::prelude::*;
use theme::LETTERBOX;

const SIDEBAR_W: f32 = 270.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "Movement Lab".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

fn handle_input(world: &mut GameEngine) {
    world.input.left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A);
    world.input.right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D);
    world.input.slow_mo_held = is_key_down(KeyCode::T);

    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
        world.queue_jump();
    }
    if is_key_released(KeyCode::Space) {
        world.release_jump();
    }
    if is_key_pressed(KeyCode::LeftShift) {
        world.trigger_dash();
    }
    if is_key_pressed(KeyCode::G) {
        world.toggle_gravity();
    }
    if is_key_pressed(KeyCode::F) {
        world.toggle_freeze();
    }
}

/// Fit world_w × world_h into avail_w × avail_h, centered, preserving aspect.
fn fit_viewport(avail_w: f32, avail_h: f32, world_w: f32, world_h: f32) -> (i32, i32, i32, i32) {
    let world_aspect = world_w / world_h;
    let avail_aspect = avail_w / avail_h;
    let (vw, vh) = if avail_aspect > world_aspect {
        (avail_h * world_aspect, avail_h) // pillarbox (window wider than world)
    } else {
        (avail_w, avail_w / world_aspect) // letterbox (window taller than world)
    };
    let vx = (avail_w - vw) * 0.5;
    let vy = (avail_h - vh) * 0.5;
    (vx as i32, vy as i32, vw.max(1.0) as i32, vh.max(1.0) as i32)
}

#[macroquad::main(window_conf)]
async fn main() {
    // Swap this to Level::open_void() to see the other layout
    let mut world = GameEngine::new(LevelId::DefaultArena);
    let mut acc = 0.0;
    let mut sidebar_open = true;

    loop {
        let dt = get_frame_time().min(0.1);
        handle_input(&mut world);
        if is_key_pressed(KeyCode::Tab) {
            sidebar_open = !sidebar_open
        }

        acc += dt;
        while acc >= TICK {
            world.step(TICK);
            acc -= TICK;
        }

        let alpha = acc / TICK;
        // Viewport depends on window/sidebar; Camera scales to the Level's dimensions
        let sidebar_px = if sidebar_open { SIDEBAR_W } else { 0.0 };
        let avail_w = screen_width() - sidebar_px;
        let avail_h = screen_height();
        let (vx, vy, vw, vh) =
            fit_viewport(avail_w, avail_h, world.level.width, world.level.height);

        clear_background(LETTERBOX);

        set_camera(&render::arena_camera(
            (vx, vy, vw, vh),
            world.level.width,
            world.level.height,
        ));
        render::draw_world(&world, alpha);

        set_default_camera();
        draw_text(format!("FPS: {}", get_fps()), 12.0, 22.0, 18.0, WHITE);
        if sidebar_open {
            render::draw_sidebar(&mut world, screen_width() - SIDEBAR_W, SIDEBAR_W);
        }

        next_frame().await
    }
}
