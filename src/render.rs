// src/render.rs (New File)
use crate::engine::{GameEngine, MovementModel, MovementParams};
use crate::theme::{
    ARENA_BG, ORB_ACTIVE, ORB_FROZEN, PLATFORM, PLAYER, PLAYER_DASHING, PLAYER_EYE, SIDEBAR_BG,
    SIDEBAR_BORDER, trail_color,
};
use macroquad::prelude::*;
use macroquad::ui::{Skin, hash, root_ui, widgets};
use std::ops::Range;

fn slider(ui: &mut macroquad::ui::Ui, label: &str, value: &mut f32, range: Range<f32>) {
    ui.label(None, &format!("{}: {:.2}", label, *value));
    widgets::Slider::new(hash!(label), range).ui(ui, value);
}
pub fn arena_camera(viewport: (i32, i32, i32, i32), world_w: f32, world_h: f32) -> Camera2D {
    let mut cam = Camera2D {
        viewport: Some(viewport),
        ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, world_w, world_h))
    };
    cam.zoom.y = -cam.zoom.y; // Flip Y
    cam
}

pub fn draw_world(world: &GameEngine, alpha: f32) {
    draw_rectangle(0.0, 0.0, world.level.width, world.level.height, ARENA_BG);
    let player = world.player.render_bounds(alpha);

    for p in &world.level.platforms {
        draw_rectangle(p.x, p.y, p.w, p.h, PLATFORM);
    }

    let orb_color = if world.world_frozen {
        ORB_FROZEN
    } else {
        ORB_ACTIVE
    };
    for orb in &world.level.orbs {
        draw_circle(orb.x, orb.y, orb.radius, orb_color);
    }

    for &(tx, ty, alpha) in &world.player.trail {
        draw_rectangle(tx, ty, player.w, player.h, trail_color(alpha));
    }

    let player_color = if world.player.dash_timer > 0.0 {
        PLAYER_DASHING
    } else {
        PLAYER
    };

    draw_rectangle(player.x, player.y, player.w, player.h, player_color);

    let eye_y = if world.gravity_dir > 0.0 {
        player.y + 8.0
    } else {
        player.y + player.h - 14.0
    };
    let eye_x = if world.player.facing > 0.0 {
        player.x + 17.0
    } else {
        player.x + 5.0
    };
    draw_rectangle(eye_x, eye_y, 6.0, 6.0, PLAYER_EYE);
}

pub fn draw_sidebar(world: &mut GameEngine, sidebar_x: f32, sidebar_w: f32) {
    draw_rectangle(sidebar_x, 0.0, sidebar_w, screen_height(), SIDEBAR_BG);
    draw_line(
        sidebar_x,
        0.0,
        sidebar_x,
        screen_height(),
        2.0,
        SIDEBAR_BORDER,
    );

    // Inside main, before the loop:
    let text_color = WHITE;

    let label_style = root_ui().style_builder().text_color(text_color).build();

    let button_style = root_ui()
        .style_builder()
        .color(Color::from_rgba(200, 200, 200, 255))
        .color_hovered(Color::from_rgba(170, 170, 170, 255))
        .color_clicked(Color::from_rgba(140, 140, 140, 255))
        .margin(RectOffset::new(5.0, 5.0, 2.0, 2.0))
        .text_color(text_color)
        .build();

    let editbox_style = root_ui()
        .style_builder()
        .color(Color::from_rgba(220, 220, 220, 255))
        .color_selected(Color::from_rgba(180, 200, 240, 255))
        .text_color(text_color)
        .build();

    let skin = Skin {
        label_style,
        button_style,
        editbox_style,
        ..root_ui().default_skin()
    };

    root_ui().push_skin(&skin);

    widgets::Group::new(hash!("sidebar"), vec2(sidebar_w, screen_height()))
        .position(vec2(sidebar_x, 0.0))
        .ui(&mut root_ui(), |ui| {
            ui.label(None, "Movement Lab");

            // Presets (compact so toggles + sliders stay reachable)
            if widgets::Button::new("Hollow Knight")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.params = MovementParams::hollow_knight();
            }
            if widgets::Button::new("Realistic")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.params = MovementParams::realistic_momentum();
            }
            if widgets::Button::new("Ghostrunner")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.params = MovementParams::ghostrunner();
            }
            if widgets::Button::new("N+ (Momentum)")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.params = MovementParams::n_plus();
            }

            // Toggles
            if widgets::Button::new("Flip Gravity (G)")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.toggle_gravity();
            }
            if widgets::Button::new("Freeze World (F)")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.toggle_freeze();
            }

            if widgets::Button::new("Respawn")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.respawn();
            }
            if widgets::Button::new(world.level_id.name())
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                world.next_level();
            }
            // Capture tuned values
            if widgets::Button::new("Print Params")
                .size(Vec2::new(238.0, 26.0))
                .ui(ui)
            {
                println!("{:#?}", world.params);
            }

            ui.label(None, &format!("— {} —", world.params.model.name()));

            match world.params.model {
                MovementModel::TargetVelocity => {
                    slider(ui, "move_speed", &mut world.params.move_speed, 50.0..1500.0);
                    slider(
                        ui,
                        "ground_accel",
                        &mut world.params.ground_accel,
                        100.0..15000.0,
                    );
                    slider(ui, "air_control", &mut world.params.air_control, 0.0..1.0);
                }
                MovementModel::ForceDrag => {
                    slider(
                        ui,
                        "move_force",
                        &mut world.params.move_force,
                        100.0..10000.0,
                    );
                }
            }

            ui.label(None, "— Vertical —");
            slider(ui, "gravity", &mut world.params.gravity, 500.0..5000.0);
            slider(
                ui,
                "fall_gravity_mult",
                &mut world.params.fall_gravity_mult,
                1.0..3.0,
            );
            slider(
                ui,
                "jump_force",
                &mut world.params.jump_force,
                200.0..1500.0,
            );
            slider(ui, "jump_cut", &mut world.params.jump_cut, 0.0..1.0);
            slider(ui, "coyote_time", &mut world.params.coyote_time, 0.0..0.5);
            // Dash + time
            ui.label(None, "— Dash / Time —");
            slider(
                ui,
                "dash_speed",
                &mut world.params.dash_speed,
                200.0..2000.0,
            );
            slider(
                ui,
                "world_time_scale",
                &mut world.params.world_time_scale,
                0.0..2.1,
            );
            slider(
                ui,
                "drag_surface",
                &mut world.params.drag_surface,
                0.1..20.0,
            );
            slider(ui, "drag_air", &mut world.params.drag_air, 0.1..20.0);
            // Terminal readouts — derived from the sliders above. Shown for both models;
            // for TargetVelocity the vx terminals just echo move_speed and fall is "—".
            let fmt = |v: Option<f32>| v.map(|x| format!("{:.0}", x)).unwrap_or_else(|| "—".into());
            ui.label(
                None,
                &format!(
                    "Term vx: surf {} | air {}",
                    fmt(world.params.terminal_vx_surface()),
                    fmt(world.params.terminal_vx_air()),
                ),
            );
            ui.label(
                None,
                &format!("Term fall: {}", fmt(world.params.terminal_fall_vy()),),
            );
        });
}
