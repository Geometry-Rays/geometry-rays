use std::cell::Cell;

use macroquad::prelude::*;

use crate::types::{GameMode, GameState, MainLevel, ObjectStruct};
use crate::funcs::*;

pub fn hitbox_collision(
    player: &mut Rect,
    centered_player: Rect,
    small_player: Rect,
    previous_player_world_left: f32,
    rotation: &mut f32,
    obj_grid: &Vec<ObjectStruct>,
    world_offset: &mut f32,
    player_cam_y: f32,
    velocity_y: &mut f32,
    gravity: &mut f32,
    default_gravity: f32,
    jump_force: &mut f32,
    default_jump_force: f32,
    movement_speed: &mut f32,
    default_movement_speed: f32,
    kill_player: &mut bool,
    is_on_ground: &mut bool,
    touching_block_ceiling: &mut bool,
    on_orb: &mut bool,
    current_gamemode: &mut GameMode,
    cc_1001: &mut Color,
    cc_1002: &mut Color,
    cc_1003: &mut Color,
    game_state: &mut GameState,
    on_pad: &mut bool,
    stars: &mut u32,
    main_levels: &mut Vec<MainLevel>,
    level_mode: u8,
    current_level: u8,
    current_mode: String,
    online_levels_beaten: &mut Vec<u16>,
    online_level_diff: u8,
    online_level_rated: bool,
    level_id: u16,
    jump_held: bool
) {
    // `world_offset` has already advanced during this tick. Keep the previous
    // value so narrow triggers are still detected when the player moves past
    // them in a single high-speed tick.
    thread_local! {
        static PREVIOUS_WORLD_OFFSET: Cell<Option<f32>> = const { Cell::new(None) };
    }
    let current_world_offset = *world_offset;
    let previous_world_offset = PREVIOUS_WORLD_OFFSET.with(|previous| {
        let old = previous.get().unwrap_or(current_world_offset);
        previous.set(Some(current_world_offset));
        old
    });
    // Snapshot of the vertical speed at the start of the tick. The block branch
    // below sets velocity_y to 0.0 when it lands the player, so reading the live
    // value for later blocks in the same loop would under-estimate how far the
    // player sank into the block this tick.
    let incoming_velocity_y = *velocity_y;

    // How far the player may be inside a block's top/bottom face before the
    // overlap counts as a real side hit instead of a landing. Falling players
    // sink up to ~|velocity_y| pixels into the block before being snapped out.
    let landing_margin = incoming_velocity_y.abs() + 5.0;

    for object in obj_grid {
        if object.no_touch != 0 {
            continue;
        }
        let obj_y = ((game_height() / 1.15 - 25.0) + (object.y as f32 - 500.0)) + 6.0;

        match object.id {
            1 => {
                *kill_player |= centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset + 15.0,
                    y: obj_y as f32 + 5.0 + player_cam_y,
                    w: 10.0,
                    h: 20.0
                });
            }

            2 | 10 | 11 | 12 | 13 | 14 => {
                let block_left = object.x as f32 - *world_offset;
                let block_right = block_left + 40.0;
                let block_top = obj_y + player_cam_y;
                let block_bottom = block_top + 40.0;
                let player_left = centered_player.x;
                let player_right = player_left + centered_player.w;
                let player_top = centered_player.y;
                let player_bottom = player_top + centered_player.h;

                // Determine whether this tick crossed a vertical block face.
                // The player must be inside the block vertically by more than
                // `landing_margin`; otherwise it is just landing on the top (or
                // bottom) face, or skimming along the seam between two blocks,
                // and must not be classified as a side hit.
                let horizontal_motion = *movement_speed;
                let vertical_overlap = player_bottom > block_top + landing_margin
                    && player_top < block_bottom - landing_margin;
                let horizontal_side_hit = vertical_overlap && if current_mode != "2" {
                    player_right <= block_left
                        && player_right + horizontal_motion >= block_left
                } else if horizontal_motion >= 0.0 {
                    player_right <= block_left
                        && player_right + horizontal_motion >= block_left
                } else {
                    player_left >= block_right
                        && player_left + horizontal_motion <= block_right
                };

                if current_mode == "2" {
                    // Resolve a crossed face in world coordinates. Camera panning
                    // changes the player's screen X, so a fixed anchor cannot be used.
                    let block_world_left = object.x as f32;
                    let block_world_right = block_world_left + 40.0;
                    let previous_player_world_right = previous_player_world_left + centered_player.w;
                    let player_world_left = centered_player.x + *world_offset;
                    let player_world_right = player_world_left + centered_player.w;
                    if player_bottom > block_top + 1.0 && player_top < block_bottom - 1.0 {
                        if previous_player_world_right <= block_world_left
                            && player_world_right >= block_world_left
                            && player_world_right > previous_player_world_right
                        {
                            *world_offset = block_world_left - (centered_player.x + centered_player.w);
                        } else if previous_player_world_left >= block_world_right
                            && player_world_left <= block_world_right
                            && player_world_left < previous_player_world_left
                        {
                            *world_offset = block_world_right - centered_player.x;
                        }
                    }
                } else {
                    *kill_player |= small_player.overlaps(&Rect {
                        x: object.x as f32 - *world_offset,
                        y: obj_y as f32 + 10.0 + player_cam_y as f32,
                        w: 3.0,
                        h: 20.0
                    });
                }

                if centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset + 3.0,
                    y: obj_y as f32 + 1.0 + player_cam_y as f32,
                    w: 35.0,
                    h: 3.0
                }) {
                    if *velocity_y >= 0.0 {
                        *is_on_ground = true;
                        if *current_gamemode != GameMode::Ball {
                            *rotation = 0.0;
                        }
                        player.y = obj_y as f32 - 19.0 + player_cam_y as f32;
                        *velocity_y = 0.0;
                    } else {
                        *touching_block_ceiling = true;
                        player.y = obj_y as f32 - 21.0 + player_cam_y as f32;
                    }
                } else {
                    *touching_block_ceiling = false;
                }

                if centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset + 3.0,
                    y: obj_y as f32 + 38.0 + player_cam_y as f32,
                    w: 35.0,
                    h: 3.0
                }) {
                    if *velocity_y <= 0.0 {
                        if *gravity < 0.0 {
                            *is_on_ground = true;
                        }

                        if *current_gamemode != GameMode::Ball {
                            *rotation = 0.0;
                        }
                        player.y = obj_y as f32 + 61.0 + player_cam_y as f32;
                        *velocity_y = 0.0;
                    } else {
                        *touching_block_ceiling = true;
                        player.y = obj_y as f32 + 65.0 + player_cam_y as f32;
                    }
                } else {
                    *touching_block_ceiling = false;
                }

                if current_mode != "2" && horizontal_side_hit {
                    *kill_player = true;
                }
            }

            3 | 21 => {
                let pad_rotation = object.rotation.rem_euclid(360);
                let pad_contact_y = if pad_rotation == 180 { obj_y } else { obj_y + 35.0 };
                if centered_player.overlaps( &Rect {
                    x: object.x as f32 - *world_offset,
                    y: pad_contact_y as f32 + player_cam_y as f32,
                    w: 40.0,
                    h: 5.0
                }) {
                    if !*on_pad {
                        if object.id == 3 {
                            if *gravity > 0.0 {
                                *velocity_y = -15.0
                            } else {
                                *velocity_y = 15.0
                            }
                        } else if object.id == 21 {
                            // Upright gravity pads set inverted gravity; upside-down
                            // pads set normal gravity, regardless of prior gravity.
                            let normalized_rotation = object.rotation.rem_euclid(360);
                            if normalized_rotation == 0 {
                                *velocity_y = -7.0;
                                *gravity = -default_gravity;
                                *jump_force = -default_jump_force;
                            } else {
                                *velocity_y = 7.0;
                                *gravity = default_gravity;
                                *jump_force = default_jump_force
                            }
                        }

                        *on_pad = true;
                        *is_on_ground = false
                    }
                }
            }

            4 | 22 | 26 => {
                if centered_player.overlaps(&Rect {
                    x: object.x as f32 - 10.0 - *world_offset,
                    y: obj_y as f32 - 10.0 + player_cam_y as f32,
                    w: 60.0,
                    h: 60.0
                }) {
                    if *on_orb && jump_held {
                        if object.id == 4 {
                            if *gravity > 0.0 {
                                *velocity_y = -13.0;
                            } else {
                                *velocity_y = 13.0;
                            }
                        } else if object.id == 22 {
                            if *gravity > 0.0 {
                                *velocity_y = -7.0;
                                *gravity = -default_gravity;
                                *jump_force = -default_jump_force;
                            } else {
                                *velocity_y = 7.0;
                                *gravity = default_gravity;
                                *jump_force = default_jump_force
                            }
                        } else if object.id == 26 {
                            *kill_player = true
                        }
                        *on_orb = false
                    }

                    *is_on_ground = false
                }
            }

            5 | 6 | 8 | 9 | 24 | 25 | 17 | 18 | 19 | 20 | 34 => {
                if centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset + if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 10.0 } else { -20.0 },
                    y: obj_y as f32 - if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 0.0 } else { -31.0 } + player_cam_y as f32,
                    w: if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 20.0 } else { 80.0 },
                    h: if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 80.0 } else { 20.0 }
                }) {
                    if object.id == 5 {
                        *jump_force = -default_jump_force;
                        *gravity = -default_gravity;
                    } else if object.id == 6 {
                        *jump_force = default_jump_force;
                        *gravity = default_gravity;
                    } else if object.id == 8 {
                        *current_gamemode = GameMode::Cube;
                        *cc_1003 = GREEN;
                    } else if object.id == 9 {
                        *current_gamemode = GameMode::Ship;
                        *cc_1003 = MAGENTA
                    } else if object.id == 24 {
                        *current_gamemode = GameMode::Ball;
                        *cc_1003 = RED
                    } else if object.id == 25 {
                        *current_gamemode = GameMode::Wave;
                        *cc_1003 = Color::from_rgba(0, 255, 255, 255)
                    } else if object.id == 34 {
                        *current_gamemode = GameMode::Ufo;
                        *cc_1003 = ORANGE;
                    } else if object.id == 17 {
                        *movement_speed = default_movement_speed * 0.85;
                    } else if object.id == 18 {
                        *movement_speed = default_movement_speed;
                    } else if object.id == 19 {
                        *movement_speed = default_movement_speed * 1.4;
                    } else if object.id == 20 {
                        *movement_speed = default_movement_speed * 1.8;
                    }

                }
            }

            7 => {
                *kill_player |= centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset + 20.0,
                    y: obj_y as f32 + if object.rotation > 145 || object.rotation < -145 { 5.0 } else { 25.0 } + player_cam_y as f32,
                    w: 10.0,
                    h: 10.0
                });
            }

            15 => {
                if centered_player.overlaps(&Rect {
                    x: object.x as f32 - *world_offset,
                    y: obj_y + player_cam_y,
                    w: 40.0,
                    h: 40.0
                }) {
                    if level_mode == 1 && !main_levels[current_level as usize].completed {
                        main_levels[current_level as usize].completed = true;
                        *stars += main_levels[current_level as usize].difficulty as u32
                    } else if level_mode == 3 && !online_levels_beaten.contains(&level_id) && online_level_rated {
                        online_levels_beaten.push(level_id);
                        *stars += online_level_diff as u32
                    }
                    *game_state = GameState::LevelComplete
                }
            }

            23 => {
                let trigger_left = object.x as f32;
                let trigger_right = trigger_left + 40.0;
                let previous_player_left = centered_player.x + previous_world_offset;
                let current_player_left = centered_player.x + current_world_offset;
                // let previous_player_right = previous_player_left + centered_player.w;
                let current_player_right = current_player_left + centered_player.w;
                let crossed_trigger = current_player_right >= trigger_left
                    && previous_player_left <= trigger_right;

                if crossed_trigger {
                    let red: u8 = object.properties.clone().unwrap()[0].parse().unwrap();
                    let green: u8 = object.properties.clone().unwrap()[1].parse().unwrap();
                    let blue: u8 = object.properties.clone().unwrap()[2].parse().unwrap();
                    let color: &String = &object.properties.clone().unwrap()[3];

                    if color == "1" {
                        *cc_1001 = Color::from_rgba(red, green, blue, 255);
                    } else if color == "2" {
                        *cc_1002 = Color::from_rgba(red, green, blue, 255);
                    }
                }
            }

            _ => {}
        }
    }
}

pub fn hitbox_draw(
    player: Rect,
    small_player: Rect,
    obj_grid: &Vec<ObjectStruct>,
    world_offset: f32,
    player_cam_y: f32,
) {
    for object in obj_grid {
        if object.no_touch != 0 {
            continue;
        }
        let obj_y = ((game_height() / 1.15 - 25.0) + (object.y as f32 - 500.0)) + 6.0;
        if object.id == 1 {
            draw_rectangle_lines(
                object.x as f32 - world_offset + 15.0,
                obj_y as f32 + 5.0,
                10.0,
                20.0,
                2.0,
                RED
            );
        }

        if object.id == 2
        || object.id == 11
        || object.id == 12
        || object.id == 13
        || object.id == 14 {
            draw_rectangle_lines(
                object.x as f32 - world_offset,
                obj_y as f32 + 10.0 + player_cam_y as f32,
                3.0,
                20.0,
                2.0,
                RED
            );

            draw_rectangle_lines(
                object.x as f32 - world_offset + 3.0,
                obj_y as f32 + 1.0 + player_cam_y as f32,
                35.0,
                3.0,
                2.0,
                BLUE
            );

            draw_rectangle_lines(
                object.x as f32 - world_offset + 3.0,
                obj_y as f32 + 38.0 + player_cam_y as f32,
                35.0,
                3.0,
                2.0,
                BLUE
            );

            draw_rectangle_lines(
                object.x as f32 - world_offset + 80.0,
                obj_y as f32 + player_cam_y as f32 + 10.0,
                3.0,
                20.0,
                2.0,
                GREEN
            )
        }

        if object.id == 3
        || object.id == 21 {
            draw_rectangle_lines(
                object.x as f32 - world_offset,
                obj_y as f32 + player_cam_y as f32 + 35.0,
                40.0,
                5.0,
                2.0,
                Color::from_rgba(0, 255, 255, 255)
            );
        }

        if object.id == 4
        || object.id == 22
        || object.id == 26 {
            draw_rectangle_lines(
                object.x as f32 - 10.0 - world_offset,
                obj_y as f32 - 10.0 + player_cam_y as f32,
                60.0,
                60.0,
                2.0,
                Color::from_rgba(0, 255, 255, 255)
            )
        }

        if object.id == 5 || object.id == 6
        || object.id == 8 || object.id == 9
        || object.id == 17 || object.id == 18 || object.id == 19 || object.id == 20
        || object.id == 24 || object.id == 25 {
            draw_rectangle_lines(
                object.x as f32 - world_offset + if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 10.0 } else { -20.0 },
                obj_y as f32 - if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 0.0 } else { -31.0 } + player_cam_y as f32,
                if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 20.0 } else { 80.0 },
                if object.rotation == 0 || object.rotation == 180 || object.rotation == -180 { 80.0 } else { 20.0 },
                2.0,
                Color::from_rgba(0, 255, 255, 255)
            )
        }

        if object.id == 7 {
            draw_rectangle_lines(
                object.x as f32 - world_offset + 20.0,
                obj_y as f32 + if object.rotation > 145 || object.rotation < -145 { 5.0 } else { 25.0 } + player_cam_y as f32,
                10.0,
                10.0,
                2.0,
                RED
            );
        }

        if object.id == 15 {
            draw_rectangle_lines(
                object.x as f32 - world_offset,
                obj_y + player_cam_y,
                40.0,
                40.0,
                2.0,
                Color::from_rgba(0, 255, 255, 255)
            );
        }

        if object.id == 23 {
            draw_rectangle_lines(
                object.x as f32 - world_offset,
                obj_y + player_cam_y,
                40.0,
                40.0,
                2.0,
                Color::from_rgba(0, 255, 255, 255)
            )
        }
    }

    draw_rectangle_lines(player.x, player.y, 40.0, 40.0, 2.0, WHITE);
    draw_rectangle_lines(small_player.x, small_player.y, small_player.w, small_player.h, 2.0, WHITE);
}
