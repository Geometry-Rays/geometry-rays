use std::cell::Cell;

pub fn physics_handle(
    on_ground: &mut bool,
    velocity_y: &Cell<f32>,
    gravity: &Cell<f32>,
    jump_force: &Cell<f32>,
    player_y: &mut f32,
    jump_pressed: bool,
    time_scale: f32,
    rotation: &mut f32
) -> f32 {
    velocity_y.set(velocity_y.get() + gravity.get() * time_scale);
    let mut accel: f32 = gravity.get();

    if *on_ground && jump_pressed {
        gravity.set(-gravity.get());
        jump_force.set(-jump_force.get());
        *player_y = if gravity.get() > 0.0 { *player_y + 1.0 } else { *player_y - 1.0 };
        velocity_y.set(if gravity.get() > 0.0 { 5.0 } else { -5.0 });
        *on_ground = false;
        accel = 0.0;
    }

    if gravity.get() < 0.0 {
        *rotation -= 2.0_f32.to_radians();
    } else {
        *rotation += 2.0_f32.to_radians();
    }

    accel
}