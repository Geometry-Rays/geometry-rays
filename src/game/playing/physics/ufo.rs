pub fn physics_handle(
    _touching_block_ceiling: bool,
    gravity: f32,
    velocity_y: &mut f32,
    jump_held: bool,
    jump_was_held: &mut bool,
    time_scale: f32,
    _rotation: &mut f32
) -> f32 {
    let gravity = gravity * 0.75;
    let jump_pressed = jump_held && !*jump_was_held;
    *jump_was_held = jump_held;

    if jump_pressed {
        *velocity_y = if gravity < 0.0 { 10.0 } else { -10.0 };
    }

    let at_terminal = if gravity < 0.0 {
        *velocity_y <= -8.0
    } else {
        *velocity_y >= 8.0
    };

    if !at_terminal {
        *velocity_y += gravity * time_scale;
        return gravity;
    }

    0.0
}
