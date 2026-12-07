use std::cell::Cell;

use macroquad::prelude::*;

use crate::{funcs::*, types::GameMode};

pub fn physics_handle(
    player: &mut Rect,
    velocity_y: &Cell<f32>,
    on_ground: &mut bool,
    rotation: &mut f32,
    world_offset: &mut f32,
    movement_speed: f32,
    current_mode: &String,
    player_cam_y: &mut f32,
    time_scale: f32,
    accel: f32,
    current_gamemode: &GameMode
) {
    let ground_y = game_height() / 1.15 - 20.0;
    // The camera follows once the player leaves this band.
    let top_margin = game_height() * 0.35;
    let bottom_margin = game_height() * 0.75;

    player.y += (velocity_y.get() + accel * (1.0 - time_scale) / 2.0) * time_scale;
    // *velocity_y += gravity;

    // if is_mouse_button_down(MouseButton::Left) && *on_ground {
    //     *velocity_y -= jump_force;
    //     *on_ground = false;
    // }

    // --- Camera follow ---
    if player.y < top_margin {
        *player_cam_y += top_margin - player.y;
        player.y = top_margin;
    } else if player.y > bottom_margin && *player_cam_y > 0.0 {
        let drop = (player.y - bottom_margin).min(*player_cam_y);
        *player_cam_y -= drop;
        player.y -= drop;
    }

    // --- Ground (the ground sits at ground_y + cam offset on screen) ---
    let ground_screen_y = ground_y + *player_cam_y;
    if player.y > ground_screen_y {
        player.y = ground_screen_y;
        velocity_y.set(0.0);
        *on_ground = true;
        if *current_gamemode != GameMode::Ball {
            *rotation = 0.0
        }
    } else if player.y < ground_screen_y - 1.0 && *current_gamemode == GameMode::Cube {
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || current_mode == "1" {
            *rotation += 0.1 * time_scale
        } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            *rotation -= 0.1 * time_scale
        } else {
            *rotation = 0.0
        }
    }

    if current_mode == "2" {
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            *world_offset -= movement_speed * time_scale
        } else if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            *world_offset += movement_speed * time_scale
        }
    } else {
        *world_offset += movement_speed * time_scale
    }
}