use std::cell::Cell;

use macroquad::input::is_key_down;

pub fn physics_handle(
    touching_block_ceiling: bool,
    gravity: f32,
    velocity_y: &Cell<f32>,
    ship_power: f32,
    ship_falling_speed: f32,
    jump_held: bool,
    time_scale: f32,
    rotation: &mut f32,
    current_mode: &String
) -> f32 {
    let mut accel: f32 = 0.0;

    if !touching_block_ceiling {
        if jump_held {
            if gravity > 0.0 {
                if velocity_y.get() > -10.0 {
                    velocity_y.set(velocity_y.get() - ship_power * time_scale);
                    accel = -ship_power;
                }
            } else {
                if velocity_y.get() < 10.0 {
                    velocity_y.set(velocity_y.get() + ship_power * time_scale);
                    accel = ship_power;
                }
            }
        } else {
            if gravity > 0.0 {
                if velocity_y.get() < 10.0 {
                    velocity_y.set(velocity_y.get() + ship_falling_speed * time_scale);
                    accel = ship_falling_speed;
                }
            } else {
                if velocity_y.get() > -10.0 {
                    velocity_y.set(velocity_y.get() - ship_falling_speed * time_scale);
                    accel = -ship_falling_speed;
                }
            }
        }
    } else {
        velocity_y.set(0.0);
    }

    let mut target_rotation = (velocity_y.get() / 10.0).clamp(-1.0, 1.0)
        * 60.0_f32.to_radians();

    if current_mode.as_str() == "2" && (is_key_down(macroquad::input::KeyCode::A) || is_key_down(macroquad::input::KeyCode::Left)) {
        target_rotation = -target_rotation;
    }

    let easing = (8.0 * time_scale).clamp(0.0, 1.0);
    *rotation += (target_rotation - *rotation) * easing;

    accel
}