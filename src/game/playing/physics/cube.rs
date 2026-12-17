pub fn physics_handle(
    velocity_y: &mut f32,
    gravity: f32,
    on_ground: &mut bool,
    jump_force: f32,
    jump_held: bool,
    time_scale: f32
) -> f32 {
    if jump_held && *on_ground {
        *velocity_y -= jump_force;
        *on_ground = false;
    }

    if *velocity_y < 20.0
    && *velocity_y > -20.0 {
        *velocity_y += gravity * time_scale;
        return gravity;
    }

    0.0
}
