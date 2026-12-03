use std::cell::Cell;

pub fn physics_handle(
    touching_block_ceiling: bool,
    gravity: f32,
    velocity_y: &Cell<f32>,
    ship_power: f32,
    ship_falling_speed: f32,
    jump_held: bool,
    time_scale: f32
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

    accel
}