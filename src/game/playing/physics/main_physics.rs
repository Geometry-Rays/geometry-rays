use macroquad::prelude::*;

use crate::{funcs::*, types::GameMode};

/// Camera pan speed relative to the player's movement speed.
const PLATFORMER_PAN_SPEED: f32 = 2.0;
/// Time in seconds for the pan to stop when released or braking at a border.
const PLATFORMER_PAN_STOP_TIME: f32 = 0.15;
/// Seconds to accelerate from rest to full speed or brake from full speed to rest.
const PLATFORMER_PLAYER_ACCEL_TIME: f32 = 0.1;
/// Minimum distance from the visible left edge to the player's center, in screen design units.
const MIN_LEFT_DISTANCE: f32 = 400.0;
/// Minimum distance from the visible right edge to the player's center, in screen design units.
const MIN_RIGHT_DISTANCE: f32 = 400.0;

pub fn platformer_left_limit() -> f32 {
    gameplay_x_from_screen_x(MIN_LEFT_DISTANCE)
}

fn platformer_right_limit() -> f32 {
    gameplay_x_from_screen_x(GAME_DESIGN_WIDTH - MIN_RIGHT_DISTANCE)
}

pub fn update_platformer_speed(speed: f32, direction: f32, dt: f32) -> f32 {
    let max_change = dt / PLATFORMER_PLAYER_ACCEL_TIME.max(f32::EPSILON);
    speed + (direction - speed).clamp(-max_change, max_change)
}

#[derive(Default)]
pub struct PlatformerCamera {
    velocity: f32,
    release_velocity: f32,
    release_elapsed: f32,
    release_duration: f32,
    was_moving: bool,
    border_brake_remaining: f32,
    border_brake_direction: f32,
}

impl PlatformerCamera {
    pub fn update(&mut self, player_x: &mut f32, world_offset: &mut f32, direction: f32, movement_speed: f32, time_scale: f32, dt: f32) {
        let target_velocity = -direction * movement_speed * 60.0 * PLATFORMER_PAN_SPEED;
        let step = if direction != 0.0 {
            self.was_moving = true;
            let pan_direction = target_velocity.signum();
            if self.border_brake_direction != pan_direction {
                self.border_brake_remaining = 0.0;
                self.border_brake_direction = 0.0;
            }
            let border = if pan_direction > 0.0 { platformer_right_limit() } else { platformer_left_limit() };
            let distance = ((border - *player_x) * pan_direction).max(0.0);
            if distance == 0.0 {
                self.velocity = 0.0;
                self.border_brake_direction = pan_direction;
                self.border_brake_remaining = 0.0;
                0.0
            } else {
                if self.border_brake_direction == 0.0 {
                    // Ease toward the requested speed before entering the braking zone.
                    let blend = 1.0 - (-12.0 * dt).exp();
                    self.velocity += (target_velocity - self.velocity) * blend;
                    let speed_toward_border = self.velocity * pan_direction * time_scale;
                    if speed_toward_border > 0.0
                        && distance <= speed_toward_border * PLATFORMER_PAN_STOP_TIME / 2.0 {
                        self.border_brake_direction = pan_direction;
                        self.border_brake_remaining = 2.0 * distance / speed_toward_border;
                    }
                }
                if self.border_brake_direction != 0.0 {
                    let remaining = self.border_brake_remaining;
                    let elapsed = dt.min(remaining);
                    if elapsed >= remaining {
                        self.velocity = 0.0;
                        self.border_brake_remaining = 0.0;
                        border - *player_x
                    } else {
                        let fraction = elapsed / remaining;
                        let distance_step = self.velocity * time_scale * elapsed * (1.0 - fraction / 2.0);
                        self.velocity *= 1.0 - fraction;
                        self.border_brake_remaining -= elapsed;
                        distance_step
                    }
                } else {
                    self.velocity * dt * time_scale
                }
            }
        } else {
            if self.was_moving {
                self.release_velocity = self.velocity;
                self.release_elapsed = 0.0;
                self.release_duration = if self.border_brake_remaining > 0.0 {
                    self.border_brake_remaining
                } else {
                    PLATFORMER_PAN_STOP_TIME
                };
                self.was_moving = false;
            }
            self.border_brake_direction = 0.0;
            self.border_brake_remaining = 0.0;
            let duration = self.release_duration.max(f32::EPSILON);
            let start = self.release_elapsed.min(duration);
            let end = (start + dt).min(duration);
            // Integrate the linear slowdown over this tick.
            let distance = self.release_velocity * (end - start)
                * (1.0 - (start + end) / (2.0 * duration));
            self.release_elapsed = end;
            self.velocity = self.release_velocity * (1.0 - end / duration);
            distance * time_scale
        };
        let proposed_x = *player_x + step;
        let next_x = proposed_x.clamp(platformer_left_limit(), platformer_right_limit());
        let actual_step = next_x - *player_x;
        *player_x = next_x;
        // A camera pan changes screen coordinates only. Keep world position fixed.
        *world_offset -= actual_step;
        if next_x != proposed_x {
            self.velocity = 0.0;
            self.release_velocity = 0.0;
        }
    }
}

pub fn physics_handle(
    player: &mut Rect,
    velocity_y: &mut f32,
    on_ground: &mut bool,
    rotation: &mut f32,
    world_offset: &mut f32,
    movement_speed: f32,
    horizontal_speed: f32,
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

    player.y += (*velocity_y + accel * (1.0 - time_scale) / 2.0) * time_scale;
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
        *velocity_y = 0.0;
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
        *world_offset += horizontal_speed * movement_speed * time_scale;
    } else {
        *world_offset += movement_speed * time_scale
    }
}
