use std::cell::Cell;

use macroquad::input::is_key_down;

pub fn physics_handle(
    velocity_y: &Cell<f32>,
    gravity: &Cell<f32>,
    vertical_wave_speed: &Cell<f32>,
    movement_speed: f32,
    jump_held: bool,
    rotation: &mut f32,
    current_mode: &String
) -> f32 {
    let wave_vertical_direction;
    let wave_go_up_or_down: f32 = if gravity.get() > 0.0 {
        -vertical_wave_speed.get()
    } else {
        vertical_wave_speed.get()
    };

    if jump_held {
        velocity_y.set(wave_go_up_or_down * movement_speed);
        if gravity.get() > 0.0 {
            wave_vertical_direction = "up";
        } else {
            wave_vertical_direction = "down";
        }
    } else {
        velocity_y.set(-(wave_go_up_or_down * movement_speed));
        if gravity.get() > 0.0 {
            wave_vertical_direction = "down";
        } else {
            wave_vertical_direction = "up";
        }
    }

    let flip_rotation = current_mode.as_str() == "2" && (is_key_down(macroquad::input::KeyCode::A) || is_key_down(macroquad::input::KeyCode::Left));
    let rotate_down = if flip_rotation {
        wave_vertical_direction == "up"
    } else {
        wave_vertical_direction == "down"
    };

    if rotate_down {
        if *rotation <= 45.0_f32.to_radians() {
            *rotation += 4.0_f32.to_radians()
        }
    } else {
        if *rotation >= -45.0_f32.to_radians() {
            *rotation -= 4.0_f32.to_radians()
        }
    }

    0.0
}