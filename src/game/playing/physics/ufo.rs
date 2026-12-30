pub fn physics_handle(
    _touching_block_ceiling: bool,
    gravity: f32,
    velocity_y: &mut f32,
    jump_held: bool,
    time_scale: f32,
    _rotation: &mut f32
) -> f32 {
    if jump_held {
        *velocity_y = if gravity < 0.0 { 13.0 } else { -13.0 };
    }

    if *velocity_y < 20.0
    && *velocity_y > -20.0 {
        *velocity_y += gravity * time_scale;
        return gravity;
    }

    0.0
}
