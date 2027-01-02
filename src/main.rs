use std::collections::HashMap;

use game::{loading::load_level, parsing::parse_level_download_response};
use macroquad::prelude::*;
use miniquad::conf::Icon;
use ureq::http::Response;
use std::convert::TryInto;

use gr_rodio::rodio_raw::OutputStream;

use gr_rodio::*;

mod funcs;
mod types;
mod game;
mod newgrounds;
use funcs::*;
use types::*;
use game::*;
use newgrounds::*;

const PHYSICS_HZ: f32 = 240.0;
const MAX_FPS: f64 = 240.0;

const MAX_TICKS_PER_FRAME: f32 = 20.0;

fn window_conf() -> Conf {
    let small_vec = get_resized_rgba_bytes("./Resources/logo.png", 16).unwrap();
    let medium_vec = get_resized_rgba_bytes("./Resources/logo.png", 32).unwrap();
    let big_vec = get_resized_rgba_bytes("./Resources/logo.png", 64).unwrap();

    let small: [u8; 16*16*4] = small_vec.try_into().unwrap();
    let medium: [u8; 32*32*4] = medium_vec.try_into().unwrap();
    let big: [u8; 64*64*4] = big_vec.try_into().unwrap();

    Conf {
        window_title: "Geometry Rays".into(),
        window_width: 1280,
        window_height: 720,
        icon: Some(Icon { small, medium, big }),
        platform: miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn draw_centered_text(text: &str, y: f32, size: u8, color: Color, font: &Font) {
    draw_text_pro(
        text,
        game_width() / 2.0 - measure_text_ex(text, size, font) / 2.0,
        y,
        size,
        color,
        font
    );
}

#[macroquad::main(window_conf)]
async fn main() {
    let app_data_dir = directories::ProjectDirs::from("com", "Geometry Rays", "Geometry Rays")
        .expect("Could not determine the user data directory")
        .data_dir()
        .to_path_buf();
    std::fs::create_dir_all(&app_data_dir)
        .expect("Could not create the Geometry Rays user data directory");
    let save_path = app_data_dir.join("save.txt");
    let level_path = app_data_dir.join("level.txt");
    let new_completions_path = app_data_dir.join("newcompletions.txt");
    let songs_dir = newgrounds_songs_dir(&app_data_dir);

    // This just loads the font used for the game.
    let font: Font = load_ttf_font("./Resources/Acme 9 Regular.ttf").await.unwrap();

    // This sets up audio output
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = rodio_raw::Sink::try_new(&stream_handle).unwrap();

    // Buttons
    let mut play_button = Button::new(
        || game_width() as f32 / 2.0 - 100.0,
        || game_height() as f32 / 2.0 - 50.0,
        || 200.0,
        || 70.0,
        "Play",
        20,
        false
    );

    let mut creator_button = Button::new(
        || game_width() as f32 / 2.0 - 100.0,
        || game_height() as f32 / 2.0 + 30.0,
        || 200.0,
        || 70.0,
        "Custom Levels",
        15,
        false
    );

    let mut back_button = Button::new(
        || 20.0,
        || 20.0,
        || 150.0,
        || 75.0,
        "Back",
        15,
        false
    );

    let creator_menu_button_width: f32 = 200.0;
    let creator_menu_button_gap = 50.0;
    let creator_menu_button_count: f32 = 4.0;
    let creator_menu_button_step = creator_menu_button_width + creator_menu_button_gap;                  // 315.0
    let creator_menu_button_total_width = creator_menu_button_count * creator_menu_button_width + (creator_menu_button_count - 1.0) * creator_menu_button_gap; // 1145.0

    // Left edge of the leftmost button, so the whole group is centered
    let first_x = move || game_width() / 2.0 - creator_menu_button_total_width / 2.0;

    let mut create_button = Button::new(
        first_x,
        || game_height() / 2.0 - 100.0,
        || 200.0,
        || 200.0,
        "Create",
        20,
        false,
    );

    let mut featured_button = Button::new(
        move || first_x() + creator_menu_button_step,
        || game_height() / 2.0 - 100.0,
        || 200.0,
        || 200.0,
        "Featured",
        20,
        false,
    );

    let mut search_button = Button::new(
        move || first_x() + creator_menu_button_step * 2.0,
        || game_height() / 2.0 - 100.0,
        || 200.0,
        || 200.0,
        "Search",
        20,
        false,
    );

    let mut level_packs_button = Button::new(
        move || first_x() + creator_menu_button_step * 3.0,
        || game_height() / 2.0 - 100.0,
        || 200.0,
        || 200.0,
        "Level Packs",
        20,
        false,
    );

    let mut editor_keybinds_button = Button::new(
        || game_width() - 210.0,
        || 10.0,
        || 200.0,
        || 70.0,
        "Editor Keybinds",
        15,
        false
    );

    let mut clear_level_button = Button::new(
        || game_width() - 240.0,
        || game_height() - 80.0,
        || 230.0,
        || 70.0,
        "Clear Editor Level",
        15,
        false
    );
    let mut clear_level_confirmation_timer = 0.0_f32;
    let mut clear_level_deleted_message = false;

    let mut build_tab_button = Button::new(
        || 15.0,
        || game_height() - 190.0,
        || 170.0,
        || 80.0,
        "Build",
        20,
        false
    );

    let mut edit_tab_button = Button::new(
        || 15.0,
        || game_height() - 100.0,
        || 170.0,
        || 80.0,
        "Edit",
        20,
        true
    );

    let mut editor_back_button = Button::new(
        || game_width() - 120.0,
        || 20.0,
        || 100.0,
        || 100.0,
        "Back",
        15,
        false
    );

    let mut editor_save_button = Button::new(
        || game_width() - 240.0,
        || 20.0,
        || 100.0,
        || 100.0,
        "Save",
        15,
        false
    );

    let mut editor_options_button = Button::new(
        || game_width() - 120.0,
        || 140.0,
        || 100.0,
        || 100.0,
        "Options",
        15,
        false
    );

    let mut editor_upload_button = Button::new(
        || game_width() - 240.0,
        || 140.0,
        || 100.0,
        || 100.0,
        "Upload",
        15,
        false
    );

    let mut edit_obj_button = Button::new(
        || game_width() - 240.0,
        || 260.0,
        || 220.0,
        || 75.0,
        "Edit Obj",
        15,
        false
    );

    let mut no_touch_button = Button::new(
        || game_width() - 240.0,
        || 350.0,
        || 100.0,
        || 75.0,
        "No Touch",
        13,
        true
    );

    let mut hide_button = Button::new(
        || game_width() - 120.0,
        || 350.0,
        || 100.0,
        || 75.0,
        "Hide",
        13,
        true
    );

    let mut object_layer_textbox = TextBox::new(
        || game_width() - 240.0,
        || 440.0,
        || 220.0,
        || 75.0,
        "Object Layer",
        "-1",
        20,
        4,
        false
    );

    let mut editor_playtest_button = Button::new(
        || 20.0,
        || 100.0,
        || 130.0,
        || 130.0,
        "Playtest",
        15,
        false
    );

    let mut bg_red_textbox = TextBox::new(
        || game_width() - 360.0,
        || 10.0,
        || 110.0,
        || 50.0,
        "Red",
        "",
        25,
        3,
        false
    );

    let mut bg_green_textbox = TextBox::new(
        || game_width() - 240.0,
        || 10.0,
        || 110.0,
        || 50.0,
        "Green",
        "",
        20,
        3,
        false
    );

    let mut bg_blue_textbox = TextBox::new(
        || game_width() - 120.0,
        || 10.0,
        || 110.0,
        || 50.0,
        "Blue",
        "",
        25,
        3,
        false
    );

    let mut grnd_red_textbox = TextBox::new(
        || game_width() - 360.0,
        || 80.0,
        || 110.0,
        || 50.0,
        "Red",
        "",
        25,
        3,
        false
    );

    let mut grnd_green_textbox = TextBox::new(
        || game_width() - 240.0,
        || 80.0,
        || 110.0,
        || 50.0,
        "Green",
        "",
        20,
        3,
        false
    );

    let mut grnd_blue_textbox = TextBox::new(
        || game_width() - 120.0,
        || 80.0,
        || 110.0,
        || 50.0,
        "Blue",
        "",
        25,
        3,
        false
    );

    let mut level_download_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0) - 220.0,
        || (game_height() / 2.0) - (55.0 / 2.0),
        || 200.0,
        || 75.0,
        "Search ID",
        15,
        false
    );

    let mut search_name_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0),
        || (game_height() / 2.0) - (55.0 / 2.0),
        || 200.0,
        || 75.0,
        "Search Name",
        15,
        false
    );

    let mut search_author_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0) + 220.0,
        || (game_height() / 2.0) - (55.0 / 2.0),
        || 200.0,
        || 75.0,
        "Search Author",
        15,
        false
    );

    let mut recent_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0),
        || (game_height() / 2.0) - (55.0 / 2.0) + 95.0,
        || 200.0,
        || 75.0,
        "Recent Levels",
        15,
        false
    );

    let mut most_likes_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0) + 220.0,
        || (game_height() / 2.0) - (55.0 / 2.0) + 95.0,
        || 200.0,
        || 75.0,
        "Likes",
        15,
        false
    );

    let mut most_downloads_button = Button::new(
        || (game_width() / 2.0) - (200.0 / 2.0) - 220.0,
        || (game_height() / 2.0) - (55.0 / 2.0) + 95.0,
        || 200.0,
        || 75.0,
        "Downloads",
        15,
        false
    );

    let mut level_id_textbox = TextBox::new(
        || (game_width() / 2.0) - (500.0 / 2.0),
        || ((game_height() / 2.0) - (55.0 / 2.0)) - 80.0,
        || 500.0,
        || 55.0,
        "Level ID, Name, Or Creator",
        "",
        18,
        18,
        false,
    );

    let mut song_id_textbox = TextBox::new(
        || (game_width() / 2.0) - (350.0 / 2.0),
        || game_height() - 125.0,
        || 350.0,
        || 55.0,
        "Song ID",
        "",
        18,
        22,
        false,
    );



    let mut level_play_button = Button::new(
        || game_width() as f32 / 2.0 - 100.0,
        || game_height() as f32 / 2.0 - 50.0,
        || 200.0,
        || 100.0,
        "Play",
        20,
        false
    );

    let mut level_download_song_button = Button::new(
        || game_width() as f32 / 2.0 + 120.0,
        || game_height() as f32 / 2.0 - 25.0,
        || 240.0,
        || 50.0,
        "Download Song",
        18,
        false
    );

    let mut like_button = Button::new(
        || 525.0,
        || game_height() as f32 / 2.0 + 170.0,
        || 100.0,
        || 100.0,
        "Like",
        20,
        false
    );

    let mut dislike_button = Button::new(
        || 655.0,
        || game_height() as f32 / 2.0 + 170.0,
        || 100.0,
        || 100.0,
        "Like",
        20,
        false
    );

    let mut rate_level_button = Button::new(
        || 100.0,
        || game_height() as f32 / 2.0,
        || 100.0,
        || 100.0,
        "Rate",
        20,
        false
    );

    let mut submit_rate_button = Button::new(
        || (game_width() / 2.0) - 100.0,
        || (game_height() as f32 / 2.0) + 50.0,
        || 200.0,
        || 100.0,
        "Submit",
        20,
        false
    );

    let mut rate_level_textbox = TextBox::new(
        || (game_width() / 2.0) - 100.0,
        || (game_height() / 2.0) - 10.0,
        || 200.0,
        || 50.0,
        "Rating Status",
        "",
        18,
        1,
        false
    );

    let mut account_button = Button::new(
        || game_width() - 210.0,
        || 10.0,
        || 200.0,
        || 70.0,
        "Account",
        20,
        false
    );

    let mut chat_button = Button::new(
        || 10.0,
        || game_height() - 80.0,
        || 200.0,
        || 70.0,
        "Chat",
        20,
        false
    );

    let mut username_textbox = TextBox::new(
        || game_width() / 2.0 - (20.0 * 18.0) / 2.0,
        || game_height() / 2.0 - 27.5 - 32.5,
        || 20.0 * 18.0,
        || 55.0,
        "Username",
        "",
        18,
        20,
        false
    );

    let mut password_textbox = TextBox::new(
        || game_width() / 2.0 - (20.0 * 18.0) / 2.0,
        || game_height() / 2.0 - 27.5 + 32.5,
        || 20.0 * 18.0,
        || 55.0,
        "Password",
        "",
        18,
        20,
        false
    );

    let mut login_button: Button = Button::new(
        || game_width() / 2.0 - 100.0,
        || game_height() - 250.0,
        || 200.0,
        || 100.0,
        "Login",
        20,
        false
    );

    let mut register_button: Button = Button::new(
        || game_width() / 2.0 - 100.0,
        || game_height() - 130.0,
        || 200.0,
        || 100.0,
        "Register",
        20,
        false
    );

    let mut mod_req_button: Button = Button::new(
        || 10.0,
        || game_height() - 90.0,
        || 80.0,
        || 80.0,
        "Req",
        20,
        false
    );

    let mut level_name_textbox = TextBox::new(
        || game_width() as f32 / 2.0 - 20.0 * 30.0 / 1.9 / 2.0,
        || game_height() as f32 / 2.0 - 50.0,
        || 20.0 * 30.0 / 1.9,
        || 50.0,
        "Name",
        "",
        20,
        20,
        true
    );

    let mut level_desc_textbox = TextBox::new(
        || game_width() as f32 / 2.0 - 50.0 * 30.0 / 1.9 / 2.0,
        || game_height() as f32 / 2.0 + 50.0,
        || 50.0 * 30.0 / 1.9,
        || 50.0,
        "Description",
        "",
        20,
        50,
        true
    );

    let mut upload_button: Button = Button::new(
        || game_width() / 2.0 - 100.0,
        || game_height() - 150.0,
        || 200.0,
        || 100.0,
        "Upload",
        20,
        false
    );

    let mut plat_classic_button = Button::new(
        || 20.0,
        || game_height() - 170.0,
        || 150.0,
        || 150.0,
        "Classic",
        15,
        false
    );

    let mut bg_color_button = Button::new(
        || 20.0,
        || game_height() - 170.0,
        || 150.0,
        || 150.0,
        "Bg",
        15,
        false
    );

    let mut grnd_color_button = Button::new(
        || 180.0,
        || game_height() - 170.0,
        || 150.0,
        || 150.0,
        "Ground",
        15,
        false
    );

    let mut send_chat_button = Button::new(
        || game_width() - 130.0,
        || game_height() - 80.0,
        || 120.0,
        || 70.0,
        "Send",
        15,
        false
    );

    let mut chat_textbox = TextBox::new(
        || 10.0,
        || game_height() - 80.0,
        || game_width() - 150.0,
        || 70.0,
        "Message",
        "",
        13,
        50,
        true
    );

    let mut password_show_hide_button = Button::new(
        || game_width() / 2.0 + 200.0,
        || game_height() / 2.0 - 27.5 + 32.5,
        || 100.0,
        || 50.0,
        "Show",
        16,
        true
    );

    let mut official_song_button = Button::new(
        || game_width() / 2.0 - 240.0 / 2.0 - 130.0,
        || game_height() - 200.0,
        || 240.0,
        || 60.0,
        "Official Song",
        16,
        false
    );

    let mut newgrounds_song_button = Button::new(
        || game_width() / 2.0 - 240.0 / 2.0 + 130.0,
        || game_height() - 200.0,
        || 240.0,
        || 60.0,
        "Newgrounds Song",
        16,
        true
    );

    let version: &str = env!("CARGO_PKG_VERSION");

    // Url's for server requests
    let main_url = "https://georays.puppet57.xyz/php-code/".to_string();
    let latest_version_url: String = format!("{}get-latest-version.php?ver={}", main_url, version).to_string();
    let splash_text_url: String = format!("{}get-splash-text.php?ver={}", main_url, version).to_string();
    let download_url: String = format!("{}download-level.php?ver={}", main_url, version);
    let upload_url: String = format!("{}upload-level.php", main_url).to_string();
    let login_url: String = format!("{}login.php", main_url);
    let register_url: String = format!("{}register.php", main_url).to_string();
    let mod_req_url: String = format!("{}req-mod.php", main_url).to_string();
    let get_chat_url: String = format!("{}get-chats.php?ver={}", main_url, version);
    let send_chat_url: String = format!("{}send-chat.php", main_url);
    let level_packs_url: String = format!("{}level-packs.php?ver={}", main_url, version);
    let get_level_pack_url: String = format!("{}get-level-pack.php?ver={}", main_url, version);
    let get_level_list_url: String = format!("{}get-level-list.php?ver={}&send-new-values=1", main_url, version);
    let get_featured_url: String = format!("{}get-featured.php?ver={}", main_url, version);
    let get_recent_levels_url: String = format!("{}get-recent-levels.php?ver={}", main_url, version);
    let get_most_downloaded_url: String = format!("{}get-most-downloaded.php?ver={}", main_url, version);
    let get_most_liked_url: String = format!("{}get-most-liked.php?ver={}", main_url, version);
    let author_search_url: String = format!("{}level-author-search.php?ver={}", main_url, version);
    let name_search_url: String = format!("{}level-name-search.php?ver={}", main_url, version);
    let rate_level_url: String = format!("{}rate-level.php", main_url);

    println!("Defining important game variables..");
    let mut game_state: GameState = GameState::Menu;
    let mut back_button_destination: GameState = GameState::Menu;
    let mut level_list_back_destination: GameState = GameState::CreatorMenu;
    let mut backspace_destination: GameState = GameState::LevelSelect;
    let mut player: Rect = Rect { x: 200.0, y: game_height() / 1.15, w: 40.0, h: 40.0 };
    let mut centered_player: Rect;
    let mut small_player: Rect;
    let mut on_ground: bool = true;
    let mut touching_block_ceiling: bool = false;
    let mut obj_grid: Vec<ObjectStruct> = vec![];
    let mut debug_mode: bool = false;
    let mut world_offset: f32 = 0.0;
    let mut player_cam_y: f32 = 0.0;
    let mut kill_player: bool = false;
    let mut on_orb: bool = false;
    let mut current_gamemode: GameMode = GameMode::Cube;
    let master_volume: f32 = if std::env::args_os().skip(1).any(|arg| arg == "--mute") {
        0.0
    } else {
        1.5
    };
    let mut is_mod: bool = false;

    println!("Defining object types..");
    let obj_btn_offset: f32 = 65.0;
    let mut obj_types: HashMap<u16, ObjectType> = HashMap::new();
    object_types::create_object_types(&mut obj_types, obj_btn_offset);
    println!("Last object id: {}", obj_types.len());

    println!("Defining physics values..");
    let mut velocity_y: f32 = 0.0;
    let mut gravity: f32 = 0.8;
    let default_gravity: f32 = gravity;
    let mut jump_force: f32 = 13.0;
    let default_jump_force: f32 = jump_force;
    let mut rotation: f32 = 0.0;
    let mut movement_speed: f32 = 6.0;
    let default_movement_speed: f32 = movement_speed;
    let ship_power: f32 = 0.7;
    let ship_falling_speed: f32 = 0.5;
    let vertical_wave_speed: f32 = 1.1;
    let game_tps: f32 = 60.0;

    println!("Setting up editor stuff..");
    let mut current_tab: u8 = 1;
    let mut cam_pos_y: f32 = 0.0;
    let mut cam_pos_x: f32 = 0.0;
    let mut current_obj: u16 = 1;
    let mut selected_obj: u16 = 0;
    let grid_size: u8 = 40;
    let mut level_mode: u8 = 1;
    let mut level_options_type: u8 = 1;

    println!("Getting latest version...");
    // Moved to right above the server endpoint variables
    // let version: &str = env!("CARGO_PKG_VERSION");
    let level_version: &str = "F-2.0";
    let latest_version_result: Result<Response<ureq::Body>, ureq::Error> = ureq::get(latest_version_url)
        .query("fyre", "fyre")
        .call();
    let mut latest_version: String = "".to_string();
    println!("{}", latest_version);

    match latest_version_result {
        Ok(value) => {
            latest_version = value.into_body().read_to_string().unwrap();
        }

        Err(error) => {
            latest_version = error.to_string();

            println!("{}", latest_version);
        }
    }

    println!("Getting splash text...");
    let splash_texts_result: Result<Response<ureq::Body>, ureq::Error> = ureq::get(splash_text_url)
        .query("fyre", "fyre")
        .call();
    let mut splash_text_list: String = "".to_string();
    println!("{}", splash_text_list);

    match splash_texts_result {
        Ok(value) => {
            splash_text_list = value.into_body().read_to_string().unwrap();
        }

        Err(error) => {
            splash_text_list = error.to_string();

            println!("{}", splash_text_list);
        }
    }

    let mut splash_text: String = String::new();
    let mut splash_text_color: String = String::new();
    let mut splash_text_size: u8 = 25;
    let mut splash_text_extra: String = String::new();

    parsing::parse_splash_text_list(
        splash_text_list,
        &mut splash_text,
        &mut splash_text_color,
        &mut splash_text_size,
        &mut splash_text_extra
    );

    println!("Preparing more values...");
    let default_level: &str = &format!(
        "version:{};song:./Resources/Music/main-level-songs/0.mp3;mode:1;cc_1001:0,0,0.392;cc_1002:0,0,0.392;;;x:400;y:480;rot:0;id:1",
        level_version
    );
    let mut main_levels: Vec<MainLevel> = vec![
        MainLevel::new(
            "Plummet",
            1,
            "./Resources/Music/main-level-songs/0.mp3",
            "1f1n1ty",
            "Puppet",
            std::fs::read_to_string("./Resources/main-levels/0.txt").unwrap()
        ),

        MainLevel::new(
            "Color Blockade",
            3,
            "./Resources/Music/main-level-songs/1.mp3",
            "Waterflame",
            "Puppet",
            std::fs::read_to_string("./Resources/main-levels/1.txt").unwrap()
        ),

        MainLevel::new(
            "Ultimate Destruction",
            2,
            "./Resources/Music/main-level-songs/2.mp3",
            "TMM43",
            "Puppet",
            std::fs::read_to_string("./Resources/main-levels/2.txt").unwrap()
        ),

        MainLevel::new(
            "Detorium",
            4,
            "./Resources/Music/main-level-songs/3.mp3",
            "Fluix",
            "Fluix",
            std::fs::read_to_string("./Resources/main-levels/3.txt").unwrap()
        ),

        MainLevel::new(
            "Foundry",
            2,
            "./Resources/Music/main-level-songs/4.mp3",
            "Fluix",
            "Puppet",
            std::fs::read_to_string("./Resources/main-levels/4.txt").unwrap()
        ),

        MainLevel::new(
            "Endgame",
            4,
            "./Resources/Music/main-level-songs/5.mp3",
            "Waterflame",
            "Puppet",
            std::fs::read_to_string("./Resources/main-levels/5.txt").unwrap()
        ),
    ];
    let mut current_level: u8 = 0;
    let mut current_song: String = main_levels[0].song.to_string();
    let mut current_song_type: i32 = 0;
    let mut current_song_index: u8 = 0;
    let hidden_obj_types: Vec<u16> = vec![
        15,
        23
    ];
    let mut on_pad_timer: Timer = Timer::new(0.1);
    let mut on_pad: bool = false;
    let mut player_trail: Vec<Vec2> = vec![];
    let mut stars: u32 = 0;
    let mut username: String = "0".to_string();
    let mut password: String = "0".to_string();
    let mut logged_in: bool = false;
    let mut current_difficulty: u8 = 0;
    let mut bg_offset: f32 = 0.0;
    let mut current_mode: String = "1".to_string();
    let mut online_levels_beaten: Vec<u16> = vec![];
    let mut chats: String = "".to_string();
    let mut chat_timer: Timer = Timer::new(5.0);
    let (sender, receiver) = crossbeam::channel::bounded::<String>(1);
    let (level_packs_sender, level_packs_receiver) = crossbeam::channel::bounded::<String>(1);
    let (newgrounds_sender, newgrounds_receiver) = crossbeam::channel::bounded::<Result<CachedSong, String>>(1);
    let mut newgrounds_loading = false;
    let mut newgrounds_status: String = String::new();
    let (pack_ids_sender, pack_ids_receiver) = crossbeam::channel::bounded::<(String, String)>(1);
    let (level_list_sender, level_list_receiver) = crossbeam::channel::bounded::<String>(1);
    let mut level_packs: Vec<LevelPack> = Vec::new();
    let mut level_packs_loading = false;
    let mut level_packs_refresh_requested = false;
    let mut level_packs_scroll = 0.0_f32;
    let mut level_pack_play_buttons: Vec<Button> = Vec::new();
    let mut level_pack_view_request: Option<String> = None;
    let mut level_pack_view_error: Option<String> = None;
    let mut level_list: Vec<OnlineLevelSummary> = Vec::new();
    let mut level_list_loading = false;
    let mut level_list_scroll = 0.0_f32;
    let mut level_list_buttons: Vec<Button> = Vec::new();
    let old_theme: bool = true;
    let menu_text_color: Color = if old_theme { WHITE } else { RED };
    let mut show_password_input_content: bool = false;

    let mut cc_1001: Color = Color::new(0.0, 0.0, 0.2, 1.0);
    let mut cc_1002: Color = Color::new(0.0, 0.0, 0.3, 1.0);
    let mut playing_start_colors: (Color, Color) = (cc_1001, cc_1002);
    let mut cc_1003: Color = GREEN;

    println!("Loading textures...");
    // Misc textures
    let default_bg_no_gradient = load_texture("./Resources/default-bg-no-gradient.png")
        .await.expect("Failed to load background texture");
    let default_bg = load_texture("./Resources/default-bg.png")
        .await.expect("Failed to load background texture");
    let grnd_texture = load_texture("./Resources/ground.png")
        .await.expect("Failed to load ground texture");
    let star_texture = load_texture("./Resources/star.png")
        .await.expect("Failed to load star texture");
    let downloads_texture = load_texture("./Resources/downloads.png")
        .await.expect("Failed to load downloads texture");
    let like_texture = load_texture("./Resources/like.png")
        .await.expect("Failed to load like texture");
    let dislike_texture = load_texture("./Resources/dislike.png")
        .await.expect("Failed to load dislike texture");
    let logo_texture = load_texture("./Resources/logo.png")
        .await.expect("Failed to load logo texture");

    // Icon textures
    let cube_texture = load_texture("./Resources/icons/cube.png")
        .await.expect("Failed to load cube texture");
    let ship_texture = load_texture("./Resources/icons/ship.png")
        .await.expect("Failed to load ship texture");
    let ball_texture = load_texture("./Resources/icons/ball.png")
        .await.expect("Failed to load ball texture");
    let wave_texture = load_texture("./Resources/icons/wave.png")
        .await.expect("Failed to load wave texture");
    let ufo_texture = load_texture("./Resources/icons/ufo.png")
        .await.expect("Failed to load ufo texture");

    let mut difficulties: Vec<Texture2D> = vec![];

    // This just puts all the difficulty face textures into a vec
    // This is so the game can easily show difficulties
    println!("Loading difficulty faces...");
    for i in 0..11 {
        difficulties.push(
            load_texture(&format!("./Resources/difficulties/{}.png", i))
                .await.expect("Failed to load difficulty face")
        );
    }

    // This handles migrating an old level save to the new location
    let legacy_level_path = std::path::Path::new("./save-data/level.txt");
    if !level_path.exists() && legacy_level_path.exists() {
        println!("Migrating level file to the new save folder {:?}", &level_path);
        if let Err(error) = std::fs::copy(legacy_level_path, &level_path) {
            eprintln!("Could not migrate editor level from the old save system: {}", error);
        }
    }
    match std::fs::read_to_string(&level_path) {
        Ok(level_file) => {
            if !level_file.starts_with("version:") {
                let _ = std::fs::write(&level_path, default_level);
            }
        }

        Err(error) => {
            println!("{}", error);
            std::fs::write(&level_path, default_level)
                .expect("Failed to create default editor level");
        }
    }

    // This handles migrating an old savefile to the new location
    let default_save_file: String = "stars:0;user:0;pass:0;;;0:0;1:0;2:0;3:0;4:0;;;0".to_string();
    let legacy_save_path = std::path::Path::new("./save-data/save.txt");
    if !save_path.exists() && legacy_save_path.exists() {
        println!("Migrating savefile to the new save folder {:?}", &save_path);
        if let Err(error) = std::fs::copy(legacy_save_path, &save_path) {
            eprintln!("Could not migrate legacy progress save: {}", error);
        }
    }
    match std::fs::read_to_string(&save_path) {
        Ok(save_file) => {
            if !save_file.starts_with("stars:") {
                let _ = std::fs::write(&save_path, default_save_file);
            }
        }

        Err(error) => {
            println!("{}", error);
            std::fs::write(&save_path, &default_save_file)
                .expect("Failed to create default progress save");
        }
    }

    // Remove line breaks before parsing the progress save.
    // Some text editors append them but newlines break parsing and cause crashes.
    let save_contents = std::fs::read_to_string(&save_path)
        .expect("Failed to read save file before removing newlines");
    let save_contents_without_newlines: String = save_contents
        .chars()
        .filter(|character| *character != '\n' && *character != '\r')
        .collect();
    std::fs::write(&save_path, save_contents_without_newlines)
        .expect("Failed to save progress file without newlines");

    // Values for server responses
    let mut level_download_response: String = "".to_string();
    let mut online_level_name: String = "".to_string();
    let mut online_level_desc: String = "".to_string();
    let mut online_level_data: String = "".to_string();
    let mut online_song_id: Option<String> = None;
    let mut level_song_skip_armed: bool = false;
    let mut online_level_diff: u8 = 0;
    let mut online_level_rated: bool = false;
    let mut online_level_creator: String = "".to_string();
    let mut online_level_downloads: String = "".to_string();
    let mut online_level_likes: String = "".to_string();
    let mut online_level_dislikes: String = "".to_string();
    let mut show_level_not_found: bool = false;
    let mut login_response: String = "".to_string();
    let mut mod_req_response: String = "".to_string();
    let mut level_upload_response: String = "".to_string();
    let mut send_chat_response: String = "".to_string();
    let mut level_rating_response: String = "".to_string();
    let mut level_rate_response: String = "".to_string();
    let mut level_rating_response_timer: f32 = 0.0;

    let save_file: String = std::fs::read_to_string(&save_path)
        .expect("Failed to load save file");

    println!("Loading save data...");
    // Totally not copied from the old client at all
    let values_levels: Vec<&str> = save_file.split(";;;").collect();
    let save_pairs: Vec<&str> = values_levels[0].split(";").collect();
    let levels_completed: Vec<&str> = values_levels[1].split(";").collect();
    let online_levels_completed: Vec<&str> = values_levels[2].split(";").collect();
    for pair in save_pairs {
        let key_value: Vec<&str> = pair.split(":").collect();

        if key_value[0] == "stars" {
            stars = key_value[1].parse::<u32>().unwrap();
        }

        if key_value[0] == "user" {
            if key_value[1] != "0" {
                username = key_value[1].to_string();
            }
        }

        if key_value[0] == "pass" {
            if key_value[1] != "0" {
                password = key_value[1].to_string();
            }
        }
    }

    // This is for checking what main levels you have completed
    // The first five levels stay in the legacy section. Ignore any extra
    // entries there except for slot 5, which released 1.6.0 used for Endgame.
    for (level_index, level) in levels_completed.iter().take(5).enumerate() {
        if let (Some(main_level), Some((_, completed))) =
            (main_levels.get_mut(level_index), level.split_once(':'))
        {
            if completed == "1" {
                main_level.completed = true;
            }
        }
    }

    // Newer levels (index 5 onward) use their own file so old clients that
    // rewrite save.txt cannot erase this completion data.
    let newer_levels_completed = std::fs::read_to_string(&new_completions_path)
        .unwrap_or_default();
    for (offset, main_level) in main_levels.iter_mut().enumerate().skip(5) {
        let completed_in_new_field = newer_levels_completed
            .chars()
            .nth(offset - 5)
            == Some('1');
        // Also accept the intermediate four-section format produced by the
        // prior patch, before moving completions into newcompletions.txt.
        let completed_in_intermediate_field = values_levels
            .get(3)
            .and_then(|field| field.chars().nth(offset - 5))
            == Some('1');
        let completed_in_legacy_1_6_0_field = offset == 5
            && levels_completed
                .get(5)
                .and_then(|level| level.split_once(':'))
                .map(|(_, completed)| completed == "1")
                .unwrap_or(false);

        if completed_in_new_field
            || completed_in_intermediate_field
            || completed_in_legacy_1_6_0_field
        {
            main_level.completed = true;
        }
    }

    // This is for checking what online levels you have completed
    for level in online_levels_completed {
        online_levels_beaten.push(level.parse().unwrap());
    }

    // This is for auto login
    // Auto login only runs if you have already logged in using the login page
    if username != "0" && password != "0" {
        println!("Logging in...");
        login_response = ureq::post(&login_url)
            .send_form([
                ("user", &username),
                ("pass", &password),
                ("ver", &version.to_string()),
            ])
            .unwrap()
            .into_body()
            .read_to_string()
            .unwrap();

        if login_response == "Logged in!" {
            logged_in = true;
        }
    }

    println!("Preparing main loop...");
    play_audio_path("Resources/Music/menu-music.mp3", master_volume, true, &sink);
    let mut fullscreen: bool = false;

    let mut tick_accumulator: f32 = 0.0;
    let frame_clock: std::time::Instant = std::time::Instant::now();
    let mut next_frame_time: f64 = 0.0;
    let mut was_playing: bool = false;
    let mut previous_game_state: GameState = GameState::Menu;
    let mut prev_snapshot: PlayerSnapshot = PlayerSnapshot::new(world_offset, player.x, player.y, player_cam_y, rotation, bg_offset);
    let mut platformer_camera = playing::physics::main_physics::PlatformerCamera::default();
    let mut platformer_speed: f32 = 0.0;
    let mut jump_press_pending: bool = false;
    let mut jump_release_pending: bool = false;
    let mut ufo_jump_was_held: bool = false;

    loop {
        // F11 toggles fullscreen, the game stays letterboxed to 16:9 either way
        if is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }

        // Draw everything into the centered 16:9 canvas, so the window's aspect
        // ratio never stretches or squashes the game
        set_camera(&game_camera());

        // This is so if you hit escape in the game then the game loop stops
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        let delta_time: f32 = get_frame_time();
        let mut render_alpha: f32 = 1.0;

        let mouse_x = game_mouse_position().0 as i32;
        let mouse_y = game_mouse_position().1 as i32;
        let snapped_cam_x = cam_pos_x as i32;
        let snapped_cam_y = cam_pos_y as i32;
        let snapped_x = ((mouse_x + (snapped_cam_x * 5)) / grid_size as i32) * grid_size as i32;
        let screen_height_range = (game_height() - 600.0) * (60.0 / (1005.0 - 600.0));
        let snapped_y_bugged = (((mouse_y - (snapped_cam_y * 5)) - (game_height() - (600.0 + screen_height_range)) as i32) / grid_size as i32) * grid_size as i32;
        let snapped_y: i32 = snapped_y_bugged - if snapped_y_bugged <= -40 { 40 } else { 0 };

        let current_game_state = game_state;
        let is_editor_flow = |state: GameState| matches!(
            state,
            GameState::Editor | GameState::LevelSettings | GameState::LevelUpload
        );
        if matches!(current_game_state, GameState::Editor)
        && !is_editor_flow(previous_game_state) {
            stop_audio(&sink);
        } else if is_editor_flow(previous_game_state)
        && !is_editor_flow(current_game_state)
        && !matches!(current_game_state, GameState::Playing) {
            play_audio_path("Resources/Music/menu-music.mp3", master_volume, true, &sink);
        }
        previous_game_state = current_game_state;

        if let Ok(result) = newgrounds_receiver.try_recv() {
            newgrounds_loading = false;
            match result {
                Ok(song) => {
                    newgrounds_status.clear();
                    if current_song_type == 1 && matches!(game_state, GameState::LevelSettings) {
                        current_song = song.id;
                    }
                }
                Err(error) => newgrounds_status = error,
            }
        }

        match game_state {
            GameState::Menu => {
                play_button.update(delta_time);
                creator_button.update(delta_time);
                account_button.update(delta_time);
                chat_button.update(delta_time);

                if play_button.is_clicked() {
                    game_state = GameState::LevelSelect
                }

                if creator_button.is_clicked() {
                    game_state = GameState::CreatorMenu
                }

                if account_button.is_clicked() {
                    game_state = GameState::AccountPage;
                }

                if chat_button.is_clicked() {
                    chats = ureq::get(&get_chat_url)
                        .call()
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    game_state = GameState::ChatMenu;
                }

                if is_key_pressed(KeyCode::Slash) {
                    debug_mode = true;
                }
            }

            GameState::LevelSelect => {
                back_button.update(delta_time);

                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    let load_level_result = load_level(
                        main_levels[current_level as usize].data.clone(),
                        &mut obj_grid,
                        &mut cc_1001,
                        &mut cc_1002,
                        &mut current_mode,
                        &mut current_song,
                        &mut current_song_type,
                        false,
                        main_levels.clone()
                    );

                    stop_audio(&sink);
                    play_audio_path(
                        &main_levels[current_level as usize].song,
                        master_volume,
                        false,
                        &sink
                    );

                    if load_level_result == "ok" {
                        backspace_destination = GameState::LevelSelect;
                        game_state = GameState::Playing
                    } else {
                        println!("Problem loading level: {}", load_level_result);
                    }
                }

                if back_button.is_clicked() {
                    game_state = GameState::Menu
                }

                if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A)) && current_level > 0 {
                    current_level -= 1;
                }

                if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D)) && current_level < main_levels.len() as u8 - 1 {
                    current_level += 1;
                }
            }

            GameState::Playing => {
                if !was_playing {
                    // Just entered the level, start from a clean slate
                    player.x = playing::physics::main_physics::platformer_left_limit();
                    world_offset += GAMEPLAY_ANCHOR_X - player.x;
                    platformer_camera = Default::default();
                    platformer_speed = 0.0;
                    playing_start_colors = (cc_1001, cc_1002);
                    tick_accumulator = 0.0;
                    jump_press_pending = false;
                    jump_release_pending = false;
                    prev_snapshot = PlayerSnapshot::new(world_offset, player.x, player.y, player_cam_y, rotation, bg_offset);
                }
                was_playing = true;

                jump_press_pending |= is_mouse_button_pressed(MouseButton::Left)
                    || is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::Up);
                jump_release_pending |= is_mouse_button_released(MouseButton::Left)
                    || is_key_released(KeyCode::Space)
                    || is_key_released(KeyCode::Up);

                if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::B) {
                    player.y = game_height() / 1.15;
                    world_offset = 0.0;
                    cc_1001 = playing_start_colors.0;
                    cc_1002 = playing_start_colors.1;
                    current_gamemode = GameMode::Cube;
                    cc_1003 = GREEN;
                    velocity_y = 0.0;
                    movement_speed = default_movement_speed.clone();
                    gravity = default_gravity;
                    jump_force = default_jump_force;
                    if level_mode != 2 {
                        player_trail.clear();
                    }
                    level_mode = 1;
                    player_cam_y = 0.0;

                    stop_audio(&sink);
                    play_audio_path("Resources/Music/menu-music.mp3", master_volume, true, &sink);
                    game_state = backspace_destination
                } else {
                    let tick_dt: f32 = 1.0 / PHYSICS_HZ;
                    let time_scale: f32 = game_tps.max(1.0) / PHYSICS_HZ;
                    tick_accumulator = (tick_accumulator + delta_time).min(tick_dt * MAX_TICKS_PER_FRAME);

                    while tick_accumulator >= tick_dt
                    && matches!(game_state, GameState::Playing) {
                        tick_accumulator -= tick_dt;

                        let jump_pressed: bool = std::mem::take(&mut jump_press_pending);
                        let jump_released: bool = std::mem::take(&mut jump_release_pending);
                        let jump_held: bool = jump_pressed
                            || is_mouse_button_down(MouseButton::Left)
                            || is_key_down(KeyCode::Space)
                            || is_key_down(KeyCode::Up);

                        prev_snapshot = PlayerSnapshot::new(world_offset, player.x, player.y, player_cam_y, rotation, bg_offset);

                        centered_player = Rect {
                            x: player.x - 20.0,
                            y: player.y - 20.0,
                            w: player.w,
                            h: player.h
                        };

                        small_player = centered_player;
                        small_player.x = centered_player.x + 15.0;
                        small_player.y = centered_player.y + 10.0;
                        small_player.w = 20.0;
                        small_player.h = 20.0;
                        let accel: f32 = match current_gamemode {
                            GameMode::Cube => {
                                playing::physics::cube::physics_handle(
                                    &mut velocity_y,
                                    gravity,
                                    &mut on_ground,
                                    jump_force,
                                    jump_held,
                                    time_scale
                                )
                            }
                            GameMode::Ship => {
                                playing::physics::ship::physics_handle(
                                    touching_block_ceiling,
                                    gravity,
                                    &mut velocity_y,
                                    ship_power,
                                    ship_falling_speed,
                                    jump_held,
                                    time_scale,
                                    &mut rotation,
                                    &current_mode
                                )
                            }
                            GameMode::Ball => {
                                playing::physics::ball::physics_handle(
                                    &mut on_ground,
                                    &mut velocity_y,
                                    &mut gravity,
                                    &mut jump_force,
                                    &mut player.y,
                                    jump_pressed,
                                    time_scale,
                                    &mut rotation,
                                    &current_mode
                                )
                            }
                            GameMode::Wave => {
                                playing::physics::wave::physics_handle(
                                    &mut velocity_y,
                                    gravity,
                                    vertical_wave_speed,
                                    movement_speed,
                                    jump_held,
                                    &mut rotation,
                                    &current_mode
                                )
                            }
                            GameMode::Ufo => {
                                playing::physics::ufo::physics_handle(
                                    touching_block_ceiling,
                                    gravity,
                                    &mut velocity_y,
                                    jump_held,
                                    &mut ufo_jump_was_held,
                                    time_scale,
                                    &mut rotation
                                )
                            }
                        };

                        // `on_ground` is refreshed by the collision pass below.
                        // Consume the previous tick's grounded state for this
                        // jump check, then clear it so a missed support contact
                        // cannot keep enabling jumps indefinitely.
                        on_ground = false;

                        if current_mode == "2" {
                            let direction = if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                                -1.0
                            } else if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                                1.0
                            } else {
                                0.0
                            };
                            platformer_speed = playing::physics::main_physics::update_platformer_speed(platformer_speed, direction, tick_dt);
                        }

                        let previous_player_world_left = player.x - 20.0 + world_offset;

                        playing::physics::main_physics::physics_handle(
                            &mut player,
                            &mut velocity_y,
                            &mut on_ground,
                            &mut rotation,
                            &mut world_offset,
                            movement_speed,
                            platformer_speed,
                            &current_mode,
                            &mut player_cam_y,
                            time_scale,
                            accel,
                            &current_gamemode
                        );

                        if current_mode == "2" {
                            platformer_camera.update(
                                &mut player.x,
                                &mut world_offset,
                                platformer_speed,
                                movement_speed,
                                game_tps.max(1.0) / 60.0,
                                tick_dt
                            );
                        }

                        centered_player.x = player.x - 20.0;
                        centered_player.y = player.y - 20.0;
                        small_player.x = centered_player.x + 15.0;
                        small_player.y = centered_player.y + 10.0;

                        playing::hitboxes::hitbox_collision(
                            &mut player,
                            centered_player,
                            small_player,
                            previous_player_world_left,
                            &mut rotation,
                            &obj_grid,
                            &mut world_offset,
                            player_cam_y,
                            &mut velocity_y,
                            &mut gravity,
                            default_gravity,
                            &mut jump_force,
                            default_jump_force,
                            &mut movement_speed,
                            default_movement_speed,
                            &mut kill_player,
                            &mut on_ground,
                            &mut touching_block_ceiling,
                            &mut on_orb,
                            &mut current_gamemode,
                            &mut cc_1001,
                            &mut cc_1002,
                            &mut cc_1003,
                            &mut game_state,
                            &mut on_pad,
                            &mut stars,
                            &mut main_levels,
                            level_mode,
                            current_level,
                            current_mode.clone(),
                            &mut online_levels_beaten,
                            online_level_diff,
                            online_level_rated,
                            if level_id_textbox.input == "" { 0 } else { level_id_textbox.input.parse().unwrap() },
                            jump_held
                        );

                        let mut respawned: bool = false;
                        if kill_player {
                            player.y = game_height() / 1.15;
                            world_offset = 0.0;
                            player.x = playing::physics::main_physics::platformer_left_limit();
                            world_offset += GAMEPLAY_ANCHOR_X - player.x;
                            platformer_camera = Default::default();
                            platformer_speed = 0.0;
                            current_gamemode = GameMode::Cube;
                            cc_1003 = GREEN;
                            velocity_y = 0.0;
                            movement_speed = default_movement_speed;
                            gravity = default_gravity;
                            jump_force = default_jump_force;
                            player_cam_y = 0.0;
                            kill_player = false;
                            player_trail.clear();
                            restart_audio(&sink);
                            respawned = true;
                        }

                        if jump_released {
                            on_orb = true
                        }

                        if on_pad_timer.update_with_dt(tick_dt) {
                            on_pad = false;
                        }

                        if level_mode == 2 || current_gamemode == GameMode::Wave {
                            player_trail.push(vec2(
                                player.x + world_offset,
                                player.y - player_cam_y
                            ));
                        }

                        if movement_speed > default_movement_speed * 1.3 {
                            if current_mode == "2" {
                                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                                    bg_offset -= 0.4 * movement_speed * time_scale
                                } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                                    bg_offset += 0.4 * movement_speed * time_scale
                                }
                            } else {
                                bg_offset += 0.4 * movement_speed * time_scale
                            }
                        } else {
                            if current_mode == "2" {
                                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                                    bg_offset -= 0.2 * movement_speed * time_scale
                                } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                                    bg_offset += 0.2 * movement_speed * time_scale
                                }
                            } else {
                                bg_offset += 0.2 * movement_speed * time_scale
                            }
                        }

                        if respawned {
                            prev_snapshot = PlayerSnapshot::new(world_offset, player.x, player.y, player_cam_y, rotation, bg_offset);
                        } else if (rotation - prev_snapshot.rotation).abs() > 0.5 {
                            prev_snapshot.rotation = rotation;
                        }
                    }

                    render_alpha = (tick_accumulator / tick_dt).clamp(0.0, 1.0);
                }
            }

            GameState::CreatorMenu => {
                back_button.update(delta_time);
                editor_keybinds_button.update(delta_time);
                clear_level_button.update(delta_time);
                clear_level_confirmation_timer =
                    (clear_level_confirmation_timer - delta_time).max(0.0);
                if clear_level_confirmation_timer == 0.0 {
                    clear_level_deleted_message = false;
                }

                featured_button.update(delta_time);
                create_button.update(delta_time);
                search_button.update(delta_time);
                level_packs_button.update(delta_time);

                if back_button.is_clicked() {
                    game_state = GameState::Menu
                }

                if featured_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let url = get_featured_url.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(url)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::CreatorMenu;
                    level_list_back_destination = GameState::CreatorMenu;
                    game_state = GameState::LevelList;
                }

                if editor_keybinds_button.is_clicked() {
                    game_state = GameState::EditorKeybinds;
                }

                if clear_level_button.is_clicked() {
                    if clear_level_confirmation_timer > 0.0 {
                        let _ = std::fs::write(&level_path, default_level);
                        clear_level_confirmation_timer = 3.0;
                        clear_level_deleted_message = true;
                    } else {
                        clear_level_confirmation_timer = 3.0;
                        clear_level_deleted_message = false;
                    }
                }

                if create_button.is_clicked() {
                    let level_data: String = std::fs::read_to_string(&level_path).unwrap();

                    loading::load_level(
                        level_data,
                        &mut obj_grid,
                        &mut cc_1001,
                        &mut cc_1002,
                        &mut current_mode,
                        &mut current_song,
                        &mut current_song_type,
                        true,
                        main_levels.clone()
                    );

                    if current_song_type == 0 {
                        official_song_button.is_disabled = false;
                        newgrounds_song_button.is_disabled = true;
                    }
                    else if current_song_type == 1 {
                        official_song_button.is_disabled = true;
                        newgrounds_song_button.is_disabled = false;
                    }

                    game_state = GameState::Editor
                }

                if search_button.is_clicked() {
                    game_state = GameState::SearchPage;
                }

                if level_packs_button.is_clicked() {
                    if !level_packs_loading {
                        level_packs_loading = true;
                        level_packs_refresh_requested = true;
                        let url = level_packs_url.clone();
                        let sender = level_packs_sender.clone();
                        std::thread::spawn(move || {
                            match ureq::get(url).call() {
                                Ok(response) => {
                                    if let Ok(body) = response.into_body().read_to_string() {
                                        let _ = sender.send(body);
                                    }
                                }
                                Err(error) => eprintln!("Failed to fetch level packs: {error}"),
                            }
                        });
                    }
                    level_packs_scroll = 0.0;
                    game_state = GameState::LevelPacksMenu
                }
            }

            GameState::Editor => {
                editor_back_button.update(delta_time);
                editor_save_button.update(delta_time);
                editor_options_button.update(delta_time);
                editor_upload_button.update(delta_time);
                edit_obj_button.update(delta_time);
                no_touch_button.update(delta_time);
                hide_button.update(delta_time);
                object_layer_textbox.input();

                let selected_index = obj_grid.iter().position(|object| object.selected);
                no_touch_button.is_disabled = selected_index.is_none();
                hide_button.is_disabled = selected_index.is_none();
                if let Some(index) = selected_index {
                    no_touch_button.text = (if obj_grid[index].no_touch == 0 { "No Touch: Off" } else { "No Touch: On" }).to_string();
                    hide_button.text = (if obj_grid[index].hide == 0 { "Hide: Off" } else { "Hide: On" }).to_string();
                } else {
                    no_touch_button.text = "No Touch".to_string();
                    hide_button.text = "Hide".to_string();
                }

                if no_touch_button.is_clicked() {
                    if let Some(index) = selected_index {
                        obj_grid[index].no_touch = 1 - obj_grid[index].no_touch.min(1);
                    }
                }
                if hide_button.is_clicked() {
                    if let Some(index) = selected_index {
                        obj_grid[index].hide = 1 - obj_grid[index].hide.min(1);
                    }
                }
                build_tab_button.update(delta_time);
                edit_tab_button.update(delta_time);
                editor_playtest_button.update(delta_time);

                for object in &mut obj_types {
                    object.1.button.update(delta_time);
                }

                for object in &obj_types {
                    if object.1.button.is_clicked()
                    && current_tab == 1 {
                        current_obj = object.1.id
                    }
                }

                if editor_back_button.is_clicked() {
                    player_trail.clear();
                    game_state = GameState::CreatorMenu
                }

                if editor_options_button.is_clicked() {
                    bg_red_textbox.input = (cc_1001.r * 255.0).floor().to_string();
                    bg_green_textbox.input = (cc_1001.g * 255.0).floor().to_string();
                    bg_blue_textbox.input = (cc_1001.b * 255.0).floor().to_string();

                    grnd_red_textbox.input = (cc_1002.r * 255.0).floor().to_string();
                    grnd_green_textbox.input = (cc_1002.g * 255.0).floor().to_string();
                    grnd_blue_textbox.input = (cc_1002.b * 255.0).floor().to_string();

                    level_options_type = 1;
                    game_state = GameState::LevelSettings
                }

                if edit_obj_button.is_clicked() && selected_obj == 23 {
                    let mut color_trigger_color = Color::from_rgba(0, 0, 0, 255);
                    for object in &obj_grid {
                        if object.selected && object.id == 23 {
                            let red: u8 = object.properties.clone().unwrap()[0].parse().unwrap();
                            let green: u8 = object.properties.clone().unwrap()[1].parse().unwrap();
                            let blue: u8 = object.properties.clone().unwrap()[2].parse().unwrap();

                            color_trigger_color = Color::from_rgba(red, green, blue, 255)
                        }
                    }

                    bg_red_textbox.input = (color_trigger_color.r * 255.0).floor().to_string();
                    bg_green_textbox.input = (color_trigger_color.g * 255.0).floor().to_string();
                    bg_blue_textbox.input = (color_trigger_color.b * 255.0).floor().to_string();

                    level_options_type = 2;
                    game_state = GameState::LevelSettings
                }

                if editor_upload_button.is_clicked() {
                    game_state = GameState::LevelUpload;
                }

                if build_tab_button.is_clicked() {
                    current_tab = 1;
                    build_tab_button.is_disabled = false;
                    edit_tab_button.is_disabled = true;
                }

                if edit_tab_button.is_clicked() {
                    current_tab = 2;
                    build_tab_button.is_disabled = true;
                    edit_tab_button.is_disabled = false;
                }

                if editor_playtest_button.is_clicked() {
                    level_mode = 2;
                    player_trail.clear();
                    stop_audio(&sink);
                    match song_file_path(&songs_dir, &current_song, current_song_type) {
                        Ok(path) => play_audio_path(&path, master_volume, false, &sink),
                        Err(error) => println!("Could not play song: {error}"),
                    }
                    backspace_destination = GameState::Editor;
                    game_state = GameState::Playing
                }

                if editor_save_button.is_clicked() {
                    println!("Saving level...");

                    let level_string: String = saving::level_to_string(
                        &obj_grid,
                        level_version,
                        cc_1001,
                        cc_1002,
                        current_song.clone(),
                        current_song_type,
                        current_mode.clone()
                    );

                    let save_result: Result<(), std::io::Error> = std::fs::write(
                        &level_path,
                        level_string
                    );

                    match save_result {
                        Ok(_) => {
                            println!("Saving successful!");
                        }

                        Err(error) => {
                            println!("Error while saving level: {}", error);
                        }
                    }
                }

                if game_mouse_position().1 < game_height() - 200.0
                && is_mouse_button_pressed(MouseButton::Left)
                && !editor_back_button.rect.contains(game_mouse_position().into())
                && !editor_playtest_button.rect.contains(game_mouse_position().into())
                && !editor_save_button.rect.contains(game_mouse_position().into())
                && !editor_options_button.rect.contains(game_mouse_position().into())
                && !editor_upload_button.rect.contains(game_mouse_position().into())
                && !edit_obj_button.rect.contains(game_mouse_position().into())
                && !no_touch_button.rect.contains(game_mouse_position().into())
                && !hide_button.rect.contains(game_mouse_position().into())
                && !object_layer_textbox.rect.contains(game_mouse_position().into()) {
                    editor::object_ped(
                        &mut obj_grid,
                        snapped_x,
                        snapped_y,
                        cam_pos_x,
                        cam_pos_y,
                        grid_size,
                        current_tab,
                        current_obj,
                        &mut selected_obj,
                        &object_layer_textbox.input
                    );
                }

                // All the keybinds for the editor are in this function
                editor::keybind_handler(
                    &mut cam_pos_y,
                    &mut cam_pos_x,
                    &mut obj_grid,
                    delta_time
                );

                if is_mouse_button_down(MouseButton::Middle) {
                    editor::panning(&mut cam_pos_x, &mut cam_pos_y);
                }
            }

            GameState::LevelComplete => {
                back_button.update(delta_time);

                if back_button.is_clicked() {
                    world_offset = 0.0;
                    cc_1001 = playing_start_colors.0;
                    cc_1002 = playing_start_colors.1;
                    current_gamemode = GameMode::Cube;
                    cc_1003 = GREEN;
                    velocity_y = 0.0;
                    movement_speed = default_movement_speed.clone();
                    gravity = default_gravity;
                    jump_force = default_jump_force;
                    level_mode = 1;
                    player_cam_y = 0.0;
                    player_trail.clear();

                    stop_audio(&sink);
                    play_audio_path("Resources/Music/menu-music.mp3", master_volume, true, &sink);
                    game_state = GameState::Menu
                }
            }

            GameState::LevelSettings => {
                back_button.update(delta_time);
                plat_classic_button.update(delta_time);
                bg_color_button.update(delta_time);
                grnd_color_button.update(delta_time);
                official_song_button.update(delta_time);
                newgrounds_song_button.update(delta_time);

                if official_song_button.is_clicked() {
                    current_song_type = 0;
                    current_song = main_levels[current_song_index as usize].song.clone();
                    newgrounds_status.clear();
                    official_song_button.is_disabled = false;
                    newgrounds_song_button.is_disabled = true;
                }
                if newgrounds_song_button.is_clicked() {
                    current_song_type = 1;
                    current_song = String::new();
                    newgrounds_status.clear();
                    official_song_button.is_disabled = true;
                    newgrounds_song_button.is_disabled = false;
                }
                if current_song_type == 1 {
                    song_id_textbox.input();

                    if is_key_pressed(KeyCode::Enter) && !newgrounds_loading && !song_id_textbox.input.is_empty() {
                        newgrounds_loading = true;
                        newgrounds_status.clear();
                        spawn_song_download(songs_dir.clone(), song_id_textbox.input.clone(), newgrounds_sender.clone());
                    }
                }

                if back_button.is_clicked() {
                    let mut bg_red_parse_success: bool = false;
                    match bg_red_textbox.input.parse::<u8>() {
                        Ok(value) => {
                            if level_options_type == 1 {
                                cc_1001.r = value as f32 / 255.0;
                            } else {
                                for object in &mut obj_grid {
                                    if object.selected && object.id == 23 {
                                        object.properties.as_mut().unwrap()[0] = value.to_string();
                                    }
                                }
                            }
                            bg_red_parse_success = true;
                        }

                        Err(error) => {
                            println!("Error parsing bg_red: {}", error);
                        }
                    }

                    let mut bg_green_parse_success: bool = false;
                    match bg_green_textbox.input.parse::<u8>() {
                        Ok(value) => {
                            if level_options_type == 1 {
                                cc_1001.g = value as f32 / 255.0;
                            } else {
                                for object in &mut obj_grid {
                                    if object.selected && object.id == 23 {
                                        object.properties.as_mut().unwrap()[1] = value.to_string();
                                    }
                                }
                            }
                            bg_green_parse_success = true;
                        }

                        Err(error) => {
                            println!("Error parsing bg_green: {}", error);
                        }
                    }

                    let mut bg_blue_parse_success: bool = false;
                    match bg_blue_textbox.input.parse::<u8>() {
                        Ok(value) => {
                            if level_options_type == 1 {
                                cc_1001.b = value as f32 / 255.0;
                            } else {
                                for object in &mut obj_grid {
                                    if object.selected && object.id == 23 {
                                        object.properties.as_mut().unwrap()[2] = value.to_string();
                                    }
                                }
                            }
                            bg_blue_parse_success = true;
                        }

                        Err(error) => {
                            println!("Error parsing bg_blue: {}", error);
                        }
                    }



                    let mut grnd_red_parse_success: bool = false;
                    if level_options_type == 1 {
                        match grnd_red_textbox.input.parse::<u8>() {
                            Ok(value) => {
                                cc_1002.r = value as f32 / 255.0;
                                grnd_red_parse_success = true;
                            }

                            Err(error) => {
                                println!("Error parsing grnd_red: {}", error);
                            }
                        }
                    } else {
                        grnd_red_parse_success = true
                    }

                    let mut grnd_green_parse_success: bool = false;
                    if level_options_type == 1 {
                        match grnd_green_textbox.input.parse::<u8>() {
                            Ok(value) => {
                                cc_1002.g = value as f32 / 255.0;
                                grnd_green_parse_success = true;
                            }

                            Err(error) => {
                                println!("Error parsing grnd_green: {}", error);
                            }
                        }
                    } else {
                        grnd_green_parse_success = true
                    }

                    let mut grnd_blue_parse_success: bool = false;
                    if level_options_type == 1 {
                        match grnd_blue_textbox.input.parse::<u8>() {
                            Ok(value) => {
                                cc_1002.b = value as f32 / 255.0;
                                grnd_blue_parse_success = true;
                            }

                            Err(error) => {
                                println!("Error parsing grnd_blue: {}", error);
                            }
                        }
                    } else {
                        grnd_blue_parse_success = true
                    }

                    if bg_red_parse_success
                    && bg_green_parse_success
                    && bg_blue_parse_success
                    && grnd_red_parse_success
                    && grnd_green_parse_success
                    && grnd_blue_parse_success {
                        game_state = GameState::Editor
                    }
                }

                if current_song_type == 0 {
                    if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A)) && current_song_index > 0 && level_options_type == 1 {
                        current_song_index -= 1;
                        current_song = main_levels[current_song_index as usize].song.clone();
                    }

                    if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D)) && current_song_index < main_levels.len() as u8 - 1 && level_options_type == 1 {
                        current_song_index += 1;
                        current_song = main_levels[current_song_index as usize].song.clone();
                    }
                }

                if plat_classic_button.is_clicked() && level_options_type == 1 {
                    if current_mode == "1" {
                        plat_classic_button.text = "Plat".to_string();
                        current_mode = "2".to_string();
                    } else {
                        plat_classic_button.text = "Classic".to_string();
                        current_mode = "1".to_string();
                    }
                }

                if bg_color_button.is_clicked() && level_options_type == 2 {
                    for object in &mut obj_grid {
                        if object.selected && object.id == 23 {
                            object.properties.as_mut().unwrap()[3] = "1".to_string();
                        }
                    }
                }

                if grnd_color_button.is_clicked() && level_options_type == 2 {
                    for object in &mut obj_grid {
                        if object.selected && object.id == 23 {
                            object.properties.as_mut().unwrap()[3] = "2".to_string();
                        }
                    }
                }

                bg_red_textbox.input();
                bg_green_textbox.input();
                bg_blue_textbox.input();

                grnd_red_textbox.input();
                grnd_green_textbox.input();
                grnd_blue_textbox.input();
            }

            GameState::SearchPage => {
                back_button.update(delta_time);
                level_download_button.update(delta_time);
                search_name_button.update(delta_time);
                search_author_button.update(delta_time);
                recent_button.update(delta_time);
                most_downloads_button.update(delta_time);
                most_likes_button.update(delta_time);

                if back_button.is_clicked() {
                    show_level_not_found = false;
                    game_state = GameState::CreatorMenu;
                }

                if level_download_button.is_clicked() {
                    level_download_response = ureq::get(download_url.clone())
                        .query("id", &level_id_textbox.input)
                        .call()
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    if level_download_response.clone().contains(";;;;;") {
                        parse_level_download_response(
                            level_download_response.clone(),
                            &mut online_level_name,
                            &mut online_level_desc,
                            &mut online_level_diff,
                            &mut online_level_rated,
                            &mut online_level_creator,
                            &mut online_level_downloads,
                            &mut online_level_likes,
                            &mut online_level_dislikes,
                            &mut online_level_data
                        );

                        online_song_id = level_song_id(&online_level_data);

                        level_song_skip_armed = false;
                        show_level_not_found = false;
                        back_button_destination = GameState::SearchPage;
                        game_state = GameState::LevelPage;
                    } else {
                        show_level_not_found = true;
                    }
                }

                if search_author_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let author_url = author_search_url.clone();
                    let creator = level_id_textbox.input.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(author_url)
                            .query("creator", &creator)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::SearchPage;
                    level_list_back_destination = GameState::SearchPage;
                    game_state = GameState::LevelList;
                }

                if search_name_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let name_url = name_search_url.clone();
                    let name = level_id_textbox.input.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(name_url)
                            .query("name", &name)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::SearchPage;
                    level_list_back_destination = GameState::SearchPage;
                    game_state = GameState::LevelList;
                }

                if recent_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let url = get_recent_levels_url.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(url)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::SearchPage;
                    level_list_back_destination = GameState::SearchPage;
                    game_state = GameState::LevelList;
                }

                if most_downloads_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let url = get_most_downloaded_url.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(url)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::SearchPage;
                    level_list_back_destination = GameState::SearchPage;
                    game_state = GameState::LevelList;
                }

                if most_likes_button.is_clicked() && !level_list_loading {
                    level_list.clear();
                    level_list_scroll = 0.0;
                    level_list_loading = true;
                    let url = get_most_liked_url.clone();
                    let level_list_url = get_level_list_url.clone();
                    let sender = level_list_sender.clone();
                    std::thread::spawn(move || {
                        let ids = ureq::get(url)
                            .call()
                            .and_then(|response| response.into_body().read_to_string())
                            .unwrap_or_else(|error| format!("request_error:{error}"));
                        let ids = ids.trim().to_string();
                        let result = if ids.is_empty() || ids == "invalid_request" {
                            ids
                        } else {
                            ureq::get(level_list_url)
                                .query("ids", &ids)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"))
                        };
                        let _ = sender.send(result);
                    });
                    back_button_destination = GameState::SearchPage;
                    level_list_back_destination = GameState::SearchPage;
                    game_state = GameState::LevelList;
                }

                level_id_textbox.input();
            }

            GameState::LevelPage => {
                back_button.update(delta_time);
                level_play_button.update(delta_time);
                like_button.update(delta_time);
                dislike_button.update(delta_time);
                rate_level_button.update(delta_time);

                if rate_level_button.is_clicked() {
                    game_state = GameState::LevelRateMenu;
                }

                if level_rating_response_timer > 0.0 {
                    level_rating_response_timer = (level_rating_response_timer - delta_time).max(0.0);
                    if level_rating_response_timer == 0.0 {
                        level_rating_response.clear();
                    }
                }

                if back_button.is_clicked() {
                    game_state = back_button_destination;
                }

                if let Some(song_id) = &online_song_id {
                    level_download_song_button.update(delta_time);
                    if level_download_song_button.is_clicked()
                        && !newgrounds_loading
                        && downloaded_song_label(&songs_dir, song_id).is_none()
                    {
                        newgrounds_loading = true;
                        newgrounds_status.clear();
                        spawn_song_download(songs_dir.clone(), song_id.clone(), newgrounds_sender.clone());
                    }
                }

                let song_missing = online_song_id
                    .as_ref()
                    .is_some_and(|song_id| downloaded_song_label(&songs_dir, song_id).is_none());

                let play_clicked = level_play_button.is_clicked();
                let needs_skip_confirm = play_clicked && song_missing && !level_song_skip_armed;
                if needs_skip_confirm {
                    level_song_skip_armed = true;
                }

                if play_clicked && !needs_skip_confirm {
                    let load_level_result = load_level(
                        online_level_data.clone(),
                        &mut obj_grid,
                        &mut cc_1001,
                        &mut cc_1002,
                        &mut current_mode,
                        &mut current_song,
                        &mut current_song_type,
                        true,
                        main_levels.clone()
                    );

                    stop_audio(&sink);
                    if !song_missing {
                        match song_file_path(&songs_dir, &current_song, current_song_type) {
                            Ok(path) => play_audio_path(&path, master_volume, false, &sink),
                            Err(error) => println!("Could not play song: {error}"),
                        }
                    }

                    if load_level_result == "ok" {
                        level_mode = 3;
                        backspace_destination = GameState::LevelPage;
                        game_state = GameState::Playing;
                    } else {
                        println!("Problem loading level: {}", load_level_result);
                    }
                }

                let ratemode = if like_button.is_clicked() {
                    Some("1")
                } else if dislike_button.is_clicked() {
                    Some("-1")
                } else {
                    None
                };

                if let Some(ratemode) = ratemode {
                    level_rating_response = match ureq::post("https://georays.puppet57.xyz/php-code/like-dislike.php")
                        .send_form([
                            ("user", username.as_str()),
                            ("pass", password.as_str()),
                            ("id", level_id_textbox.input.as_str()),
                            ("ratemode", ratemode),
                            ("ver", version),
                        ]) {
                        Ok(response) => response.into_body().read_to_string()
                            .unwrap_or_else(|error| format!("Request failed: {error}")),
                        Err(error) => format!("Request failed: {error}"),
                    };
                    if level_rating_response == "Level Liked!" {
                        online_level_likes = online_level_likes
                            .parse::<u32>()
                            .unwrap_or(0)
                            .saturating_add(1)
                            .to_string();
                    } else if level_rating_response == "Level Disliked!" {
                        online_level_dislikes = online_level_dislikes
                            .parse::<u32>()
                            .unwrap_or(0)
                            .saturating_add(1)
                            .to_string();
                    }
                    level_rating_response_timer = 3.0;
                }
            }

            GameState::AccountPage => {
                back_button.update(delta_time);
                login_button.update(delta_time);
                register_button.update(delta_time);
                password_show_hide_button.update(delta_time);
                mod_req_button.update(delta_time);

                if back_button.is_clicked() {
                    game_state = GameState::Menu;
                }

                if login_button.is_clicked() {
                    login_response = ureq::post(&login_url)
                        .send_form([
                            ("user", username_textbox.input.clone().as_str()),
                            ("pass", password_textbox.input.clone().as_str()),
                            ("ver", version),
                        ])
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    if login_response == "Logged in!" {
                        username = username_textbox.input.clone();
                        password = password_textbox.input.clone();
                        username_textbox.input = "".to_string();
                        password_textbox.input = "".to_string();
                        logged_in = true;
                    }
                }

                if register_button.is_clicked() {
                    login_response = ureq::post(&register_url)
                        .send_form([
                            ("user", username_textbox.input.clone().as_str()),
                            ("pass", password_textbox.input.clone().as_str()),
                            ("ver", version),
                        ])
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();
                }

                if mod_req_button.is_clicked() {
                    mod_req_response = ureq::get(mod_req_url.clone())
                        .query("user", &username)
                        .call()
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    if mod_req_response == "Mod access granted!" {
                        is_mod = true;
                    } else {
                        is_mod = false;
                    }
                }

                if password_show_hide_button.is_clicked() {
                    show_password_input_content = !show_password_input_content;
                    password_show_hide_button.text = if show_password_input_content { "Hide".to_string() } else { "Show".to_string() };
                    password_show_hide_button.is_disabled = !show_password_input_content;
                }

                username_textbox.input();
                password_textbox.input();
            }

            GameState::LevelUpload => {
                back_button.update(delta_time);
                upload_button.update(delta_time);

                if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A))
                && current_difficulty > 0
                && !level_name_textbox.active && !level_desc_textbox.active {
                    current_difficulty -= 1;
                } else if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D))
                && current_difficulty < 5
                && (!level_name_textbox.active && !level_desc_textbox.active) {
                    current_difficulty += 1;
                }

                if back_button.is_clicked() {
                    game_state = GameState::Editor;
                }

                if upload_button.is_clicked() && logged_in {
                    let level_data: String = saving::level_to_string(
                        &obj_grid,
                        level_version,
                        cc_1001,
                        cc_1002,
                        current_song.clone(),
                        current_song_type,
                        current_mode.clone()
                    );

                    level_upload_response = ureq::post(&upload_url)
                        .send_form([
                            ("name", level_name_textbox.input.clone().as_str()),
                            ("desc", level_desc_textbox.input.clone().as_str()),
                            ("data", &level_data),
                            ("creator", &username),
                            ("pass", &password),
                            ("diff", &current_difficulty.to_string()),
                            ("ver", version)
                        ])
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();
                }

                level_name_textbox.input();
                level_desc_textbox.input();
            }

            GameState::EditorKeybinds => {
                back_button.update(delta_time);

                if back_button.is_clicked() {
                    game_state = GameState::CreatorMenu;
                }
            }

            GameState::ChatMenu => {
                back_button.update(delta_time);
                send_chat_button.update(delta_time);
                chat_textbox.input();

                if back_button.is_clicked() {
                    game_state = GameState::Menu;
                }

                if send_chat_button.is_clicked()
                && chat_textbox.input.len() > 0
                && logged_in {
                    send_chat_response = ureq::post(&send_chat_url)
                        .send_form([
                            ("user", username.clone()),
                            ("pass", password.clone()),
                            ("msg", chat_textbox.input),
                            ("ver", version.to_string())
                        ])
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();
                    println!("Send chat response: {}", send_chat_response);

                    chat_textbox.input = "".to_string();
                }

                if chat_timer.update() {
                    // println!("Thread started");

                    let get_chat_url_clone = get_chat_url.clone();
                    let thread_sender = sender.clone();
                    std::thread::spawn(move || {
                        let chat = ureq::get(get_chat_url_clone)
                            .call()
                            .unwrap()
                            .into_body()
                            .read_to_string()
                            .unwrap();

                        thread_sender.send(chat).unwrap();
                    });
                }

                match receiver.try_recv() {
                    Ok(result) => {
                        chats = result
                    },
                    Err(crossbeam::channel::TryRecvError::Empty) => {}
                    Err(crossbeam::channel::TryRecvError::Disconnected) => {
                        eprintln!("Channel disconnected");
                    }
                }
            }

            GameState::LevelPacksMenu => {
                back_button.update(delta_time);

                if level_packs_refresh_requested && !level_packs_loading {
                    level_packs_loading = true;
                    level_packs_refresh_requested = true;
                    let url = level_packs_url.clone();
                    let sender = level_packs_sender.clone();
                    std::thread::spawn(move || {
                        match ureq::get(url).call() {
                            Ok(response) => {
                                if let Ok(body) = response.into_body().read_to_string() {
                                    let _ = sender.send(body);
                                }
                            }
                            Err(error) => eprintln!("Failed to fetch level packs: {error}"),
                        }
                    });
                }

                if let Ok(response) = level_packs_receiver.try_recv() {
                    level_packs = parse_level_packs_response(&response);
                    level_packs_loading = false;
                    level_packs_refresh_requested = false;
                }

                if let Some(requested_pack_id) = level_pack_view_request.clone() {
                    if let Ok((response_pack_id, ids_response)) = pack_ids_receiver.try_recv() {
                        if response_pack_id == requested_pack_id {
                            level_pack_view_request = None;
                            let ids = ids_response.trim().to_string();
                            if ids.is_empty() || ids == "invalid_request" || ids == "Level pack doesn't exist!" {
                                level_pack_view_error = Some(ids_response);
                            } else {
                                level_list.clear();
                                level_list_scroll = 0.0;
                                level_list_loading = true;
                                let url = get_level_list_url.clone();
                                let sender = level_list_sender.clone();
                                std::thread::spawn(move || {
                                    let result = ureq::get(url)
                                        .query("ids", &ids)
                                        .call()
                                        .and_then(|response| response.into_body().read_to_string())
                                        .unwrap_or_else(|error| format!("request_error:{error}"));
                                    let _ = sender.send(result);
                                });
                                level_list_back_destination = GameState::LevelPacksMenu;
                                game_state = GameState::LevelList;
                            }
                        }
                    }
                }

                let viewport_y = 125.0;
                let viewport_height = game_height() - viewport_y - 25.0;
                let row_height = 90.0;
                let row_gap = 14.0;
                let content_height = level_packs.len() as f32 * (row_height + row_gap);
                let max_scroll = (content_height - viewport_height).max(0.0);

                if mouse_wheel().1 != 0.0 {
                    let (mouse_x, mouse_y) = game_mouse_position();
                    if mouse_x >= 170.0 && mouse_x <= game_width() - 40.0
                    && mouse_y >= viewport_y && mouse_y <= viewport_y + viewport_height {
                        level_packs_scroll = (level_packs_scroll - mouse_wheel().1 * 35.0)
                            .clamp(0.0, max_scroll);
                    }
                }

                let previous_buttons = std::mem::take(&mut level_pack_play_buttons);
                for (index, _pack) in level_packs.iter().enumerate() {
                    let y = viewport_y + index as f32 * (row_height + row_gap) - level_packs_scroll;
                    let mut button = Button::new(
                        || game_width() - 190.0,
                        move || y + 15.0,
                        || 130.0,
                        || 60.0,
                        "View",
                        18,
                        false,
                    );
                    if let Some(previous) = previous_buttons.get(index) {
                        button.hover_scale = previous.hover_scale;
                        button.press_offset = previous.press_offset;
                        button.animation_timer = previous.animation_timer;
                    }
                    if y + row_height >= viewport_y && y <= viewport_y + viewport_height {
                        button.update(delta_time);
                    }
                    level_pack_play_buttons.push(button);
                }

                if level_pack_view_request.is_none() {
                    if let Some((_index, pack)) = level_packs.iter().enumerate()
                        .find(|(index, _)| level_pack_play_buttons.get(*index)
                            .map(|button| button.is_clicked()).unwrap_or(false)) {
                        let pack_id = pack.id.clone();
                        level_pack_view_error = None;
                        level_pack_view_request = Some(pack_id.clone());
                        let url = get_level_pack_url.clone();
                        let sender = pack_ids_sender.clone();
                        std::thread::spawn(move || {
                            let result = ureq::get(url)
                                .query("id", &pack_id)
                                .call()
                                .and_then(|response| response.into_body().read_to_string())
                                .unwrap_or_else(|error| format!("request_error:{error}"));
                            let _ = sender.send((pack_id, result));
                        });
                    }
                }

                if back_button.is_clicked() {
                    game_state = GameState::CreatorMenu;
                }
            },

            GameState::LevelList => {
                back_button.update(delta_time);

                if let Ok(response) = level_list_receiver.try_recv() {
                    level_list = parse_level_list_response(&response);
                    level_list_loading = false;
                }

                let viewport_y = 125.0;
                let viewport_height = game_height() - viewport_y - 25.0;
                let row_height = 120.0;
                let row_gap = 14.0;
                let content_height = level_list.len() as f32 * (row_height + row_gap);
                let max_scroll = (content_height - viewport_height).max(0.0);
                if mouse_wheel().1 != 0.0 {
                    let (mouse_x, mouse_y) = game_mouse_position();
                    if mouse_x >= 170.0 && mouse_x <= game_width() - 40.0
                    && mouse_y >= viewport_y && mouse_y <= viewport_y + viewport_height {
                        // Wheel deltas vary by platform and device. A small fixed
                        // step keeps a wheel notch from skipping several levels.
                        level_list_scroll = (level_list_scroll - mouse_wheel().1.signum() * 35.0)
                            .clamp(0.0, max_scroll);
                    }
                }

                let previous_buttons = std::mem::take(&mut level_list_buttons);
                for (index, _level) in level_list.iter().enumerate() {
                    let y = viewport_y + index as f32 * (row_height + row_gap) - level_list_scroll;
                    let mut button = Button::new(
                        || game_width() - 190.0,
                        move || y + 15.0,
                        || 130.0,
                        || 60.0,
                        "View",
                        18,
                        false,
                    );
                    if let Some(previous) = previous_buttons.get(index) {
                        button.hover_scale = previous.hover_scale;
                        button.press_offset = previous.press_offset;
                        button.animation_timer = previous.animation_timer;
                    }
                    if y + row_height >= viewport_y && y <= viewport_y + viewport_height {
                        button.update(delta_time);
                    }
                    level_list_buttons.push(button);
                }

                if let Some((_, level)) = level_list.iter().enumerate()
                    .find(|(index, _)| level_list_buttons.get(*index)
                        .map(|button| button.is_clicked()).unwrap_or(false)) {
                    level_id_textbox.input = level.id.clone();
                    level_download_response = ureq::get(download_url.clone())
                        .query("id", &level_id_textbox.input)
                        .call()
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    if level_download_response.contains(";;;;;") {
                        parse_level_download_response(
                            level_download_response.clone(),
                            &mut online_level_name,
                            &mut online_level_desc,
                            &mut online_level_diff,
                            &mut online_level_rated,
                            &mut online_level_creator,
                            &mut online_level_downloads,
                            &mut online_level_likes,
                            &mut online_level_dislikes,
                            &mut online_level_data
                        );

                        online_song_id = level_song_id(&online_level_data);

                        level_song_skip_armed = false;
                        show_level_not_found = false;
                        back_button_destination = GameState::LevelList;
                        game_state = GameState::LevelPage;
                    } else {
                        show_level_not_found = true;
                    }
                }

                if back_button.is_clicked() {
                    game_state = level_list_back_destination;
                }
            }

            GameState::LevelRateMenu => {
                back_button.update(delta_time);
                submit_rate_button.update(delta_time);
                rate_level_textbox.input();

                if submit_rate_button.is_clicked() {
                    level_rate_response = ureq::post(&rate_level_url)
                        .send_form([
                            ("user", &username),
                            ("pass", &password),
                            ("diff", &current_difficulty.clone().to_string()),
                            ("id", &level_id_textbox.input),
                            ("ratelevel", &rate_level_textbox.input),
                            ("ver", &version.to_string())
                        ])
                        .unwrap()
                        .into_body()
                        .read_to_string()
                        .unwrap();

                    println!("{}", level_rate_response);
                }

                if back_button.is_clicked() {
                    game_state = GameState::LevelPage;
                }

                if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A))
                && current_difficulty > 0
                && !rate_level_textbox.active {
                    current_difficulty -= 1;
                } else if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D))
                && current_difficulty < 10
                && !rate_level_textbox.active {
                    current_difficulty += 1;
                }
            }
        }

        if !matches!(game_state, GameState::Playing) {
            was_playing = false;
        }

        // Drawing
        // Gameplay is drawn zoomed in so the player and obstacles are bigger,
        // every other screen uses the plain design space camera
        if matches!(game_state, GameState::Playing) {
            set_camera(&gameplay_camera());
        } else {
            set_camera(&game_camera());
        }

        clear_background(BLACK);

        draw_texture_ex(
            &default_bg_no_gradient,
            -50.0,
            -75.0,
            if old_theme {
                Color::from_rgba(50, 50, 50, 255)
            } else {
                Color::from_rgba(20, 20, 20, 255)
            },
            DrawTextureParams {
                dest_size: Some(Vec2 {
                    x: default_bg_no_gradient.width() * game_width() as f32 * 0.0008,
                    y: default_bg_no_gradient.height() * game_width() as f32 * 0.0008
                }),
                source: None,
                rotation: 0.0,
                flip_x: false,
                flip_y: false,
                pivot: None
            }
        );

        match game_state {
            GameState::Menu => {
                draw_rectangle(
                    ((game_width() / 2.0) - ((logo_texture.width() * 0.13) / 2.0)) - 10.0,
                    50.0 - 10.0,
                    (logo_texture.width() * 0.13) + 20.0,
                    (logo_texture.height() * 0.13) + 20.0,
                    BLACK
                );

                draw_texture_ex(
                    &logo_texture,
                    (game_width() / 2.0) - ((logo_texture.width() * 0.13) / 2.0),
                    50.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            logo_texture.width() * 0.13,
                            logo_texture.height() * 0.13
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                draw_text_pro(
                    "Geometry Rays",
                    game_width() as f32 / 2.0 - measure_text_ex("Geometry Rays", 40, &font) / 2.0,
                    120.0 + game_height() as f32 / 7.0,
                    40,
                    menu_text_color,
                    &font
                );

                let splash_rotation = -25_f32.to_radians();
                let splash_scale = 0.9 + 0.2 * (frame_clock.elapsed().as_secs_f32() * 8.0).sin().mul_add(0.5, 0.5);
                let splash_center = vec2(game_width() / 2.0 + 250.0, 130.0 + game_height() / 7.0);
                let splash_offset = macroquad::text::get_text_center(
                    &splash_text, Some(&font), splash_text_size as u16, splash_scale, splash_rotation,
                );
                let splash_origin = splash_center - splash_offset;
                draw_text_ex(
                    &splash_text,
                    splash_origin.x,
                    splash_origin.y,
                    TextParams {
                        font_size: splash_text_size as u16,
                        font_scale: splash_scale,
                        rotation: splash_rotation,
                        font: Some(&font),
                        color: {
                            let n = u32::from_str_radix(splash_text_color.trim_start_matches('#'), 16).unwrap();
                            Color::from_hex(n)
                        },
                        ..Default::default()
                    },
                );

                if !old_theme {
                    draw_text_pro(
                        "Fyre",
                        game_width() as f32 / 2.0 - measure_text_ex("Fyre", 20, &font) / 2.0,
                        170.0 + game_height() as f32 / 7.0,
                        20,
                        ORANGE,
                        &font
                    );
                }

                draw_text_pro(
                    &format!("Version: {}", version),
                    20.0,
                    40.0,
                    15,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &format!("Latest Version: {}", latest_version),
                    20.0,
                    70.0,
                    15,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &format!("Stars: {}", stars),
                    20.0,
                    100.0,
                    15,
                    menu_text_color,
                    &font
                );

                if cfg!(debug_assertions) {
                    draw_text_pro(
                        "Developer Build",
                        game_width() - measure_text_ex("Developer Build", 30, &font) - 10.0,
                        game_height() - 10.0,
                        30,
                        GREEN,
                        &font
                    );
                }

                play_button.draw(false, None, 1.0, false, &font);
                creator_button.draw(false, None, 1.0, false, &font);
                account_button.draw(false, None, 1.0, false, &font);
                chat_button.draw(false, None, 1.0, false, &font);
            }

            GameState::LevelSelect => {
                draw_rectangle_lines(
                    (game_width() / 2.0) - (800.0 / 2.0),
                    ((game_height() / 2.0) - (350.0 / 2.0)) - 50.0,
                    800.0,
                    350.0,
                    40.0,
                    WHITE
                );

                draw_text_pro(
                    &format!("Level {}", &(current_level + 1).to_string()),
                    game_width() / 2.0 - measure_text_ex(
                        &format!("Level {}", &(current_level + 1).to_string()),
                        35,
                        &font
                    ) / 2.0,
                    50.0,
                    35,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &format!("Creator: {}", &main_levels[current_level as usize].creator),
                    game_width() / 2.0 - measure_text_ex(
                        &format!("Creator: {}", &main_levels[current_level as usize].creator),
                        35,
                        &font
                    ) / 2.0,
                    game_height() - 100.0,
                    35,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &format!("Artist: {}", &main_levels[current_level as usize].artist),
                    game_width() / 2.0 - measure_text_ex(
                        &format!("Artist: {}", &main_levels[current_level as usize].artist),
                        35,
                        &font
                    ) / 2.0,
                    game_height() - 35.0,
                    35,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &main_levels[current_level as usize].name,
                    game_width() / 2.0 - measure_text_ex(
                        &main_levels[current_level as usize].name,
                        35,
                        &font
                    ) / 2.0,
                    (game_height() / 2.0) + 50.0,
                    35,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &main_levels[current_level as usize].difficulty.to_string(),
                    (game_width() / 2.0 - measure_text_ex(
                        &main_levels[current_level as usize].difficulty.to_string(),
                        35,
                        &font
                    ) / 2.0) - 20.0,
                    game_height() - 165.0,
                    40,
                    menu_text_color,
                    &font
                );

                draw_texture_ex(
                    &star_texture,
                    ((game_width() / 2.0) - ((star_texture.width() * 0.13)) / 2.0) + 40.0,
                    game_height() - 295.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            star_texture.width() * 0.13,
                            star_texture.height() * 0.13
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                draw_texture_ex(
                    &difficulties[main_levels[current_level as usize].difficulty as usize],
                    (game_width() / 2.0) - 300.0,
                    -50.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            600.0,
                            600.0
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                back_button.draw(false, None, 1.0, false, &font);
            }

            GameState::Playing => {
                let draw_world_offset: f32 = lerp(prev_snapshot.world_offset, world_offset, render_alpha);
                let draw_player_x: f32 = lerp(prev_snapshot.player_x, player.x, render_alpha);
                let draw_player_y: f32 = lerp(prev_snapshot.player_y, player.y, render_alpha);
                let draw_cam_y: f32 = lerp(prev_snapshot.cam_y, player_cam_y, render_alpha);
                let draw_rotation: f32 = lerp(prev_snapshot.rotation, rotation, render_alpha);
                let draw_bg_offset: f32 = lerp(prev_snapshot.bg_offset, bg_offset, render_alpha);
                let draw_centered_player = Rect {
                    x: draw_player_x - 20.0,
                    y: draw_player_y - 20.0,
                    w: player.w,
                    h: player.h
                };
                let draw_small_player = Rect {
                    x: draw_centered_player.x + 15.0,
                    y: draw_centered_player.y + 10.0,
                    w: 20.0,
                    h: 20.0
                };

                for i in -1..2 {
                    draw_texture_ex(
                        &default_bg,
                        (i * 1920) as f32 - (draw_bg_offset % 1920.0),
                        0.0,
                        cc_1001,
                        DrawTextureParams {
                            dest_size: None,
                            source: None,
                            rotation: 0.0,
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );
                }

                let mut playing_order: Vec<&ObjectStruct> = obj_grid.iter().collect();
                playing_order.sort_by_key(|object| if object.layer == 0 { -1 } else { object.layer });
                let draw_playing_objects = |layer_filter: &dyn Fn(i16) -> bool| {
                    for object in playing_order.iter().copied().filter(|object| {
                        layer_filter(if object.layer == 0 { -1 } else { object.layer })
                    }) {
                        {
                            let obj_y = (game_height() / 1.15 - 25.0) + (object.y as f32 - 500.0);

                            if object.hide == 0 && !hidden_obj_types.contains(&object.id) {
                                let cull_texture: &Texture2D = &obj_types[&(object.id)].texture;
                                let cull_scale: f32 = if matches!(object.id, 17 | 18 | 19 | 20) { 0.1 } else { 0.05 };
                                let cull_w: f32 = cull_texture.width() * cull_scale;
                                let cull_h: f32 = cull_texture.height() * cull_scale;
                                let cull_x: f32 = object.x as f32 - if object.id == 8 || object.id == 9 || object.id == 24 || object.id == 25 { 40.0 } else { 0.0 } - draw_world_offset;
                                let cull_y: f32 = obj_y + if matches!(object.id, 5 | 6 | 8 | 9 | 24 | 25 | 34) { -18.0 } else { 6.0 } + draw_cam_y;
                                if !is_on_design_canvas(cull_x + cull_w / 2.0, cull_y + cull_h / 2.0, cull_w, cull_h) {
                                    continue;
                                }

                                let rotation_f32: f32 = object.rotation as f32;
                                draw_texture_ex(
                                    &obj_types[&(object.id)].texture,
                                    cull_x,
                                    cull_y,
                                    WHITE,
                                    DrawTextureParams {
                                        dest_size: Some(vec2(
                                            obj_types[&(object.id)].texture.width() * if matches!(object.id, 17 | 18 | 19 | 20) { 0.1 } else { 0.05 },
                                            obj_types[&(object.id)].texture.height() * if matches!(object.id, 17 | 18 | 19 | 20) { 0.1 } else { 0.05 }
                                        )),
                                        source: None,
                                        rotation: rotation_f32.to_radians(),
                                        flip_x: false,
                                        flip_y: false,
                                        pivot: None
                                    }
                                );
                            }
                        }
                    }
                };

                draw_playing_objects(&|layer| layer < 0);

                match current_gamemode {
                    GameMode::Cube => {
                        draw_texture_ex(
                            &cube_texture,
                            draw_player_x - 20.0,
                            draw_player_y - 20.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(40.0, 40.0)),
                                source: None,
                                rotation: draw_rotation,
                                flip_x: false,
                                flip_y: false,
                                pivot: None
                            }
                        );
                    }

                    GameMode::Ship => {
                        draw_texture_ex(
                            &ship_texture,
                            draw_player_x - 25.0,
                            draw_player_y - 25.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(50.0, 50.0)),
                                source: None,
                                rotation: draw_rotation,
                                flip_x: current_mode == "2" && (is_key_down(macroquad::input::KeyCode::A) || is_key_down(macroquad::input::KeyCode::Left)),
                                flip_y: gravity <= 0.0,
                                pivot: None
                            }
                        );
                    }

                    GameMode::Ball => {
                        draw_texture_ex(
                            &ball_texture,
                            draw_player_x - 20.0,
                            draw_player_y - 20.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(40.0, 40.0)),
                                source: None,
                                rotation: draw_rotation,
                                flip_x: false,
                                flip_y: false,
                                pivot: None
                            }
                        );
                    }

                    GameMode::Wave => {
                        draw_texture_ex(
                            &wave_texture,
                            draw_player_x - 20.0,
                            draw_player_y - 20.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(40.0, 40.0)),
                                source: None,
                                rotation: draw_rotation,
                                flip_x: current_mode == "2" && (is_key_down(macroquad::input::KeyCode::A) || is_key_down(macroquad::input::KeyCode::Left)),
                                flip_y: false,
                                pivot: None
                            }
                        );
                    }

                    GameMode::Ufo => {
                        draw_texture_ex(
                            &ufo_texture,
                            draw_player_x - 20.0,
                            draw_player_y - 20.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(40.0, 40.0)),
                                source: None,
                                rotation: draw_rotation,
                                flip_x: current_mode == "2" && (is_key_down(macroquad::input::KeyCode::A) || is_key_down(macroquad::input::KeyCode::Left)),
                                flip_y: gravity <= 0.0,
                                pivot: None
                            }
                        );
                    }
                }

                draw_playing_objects(&|layer| layer > 0);

                // Draws the ground
                for i in -1..game_width() as i32 / 160 + 2 {
                    draw_texture_ex(
                        &grnd_texture,
                        i as f32 * 155.0 - (draw_world_offset % 155.0),
                        game_height() / 1.15 + draw_cam_y,
                        cc_1002,
                        DrawTextureParams {
                            dest_size: Some(vec2(
                                160.0,
                                160.0
                            )),
                            source: None,
                            rotation: 0.0,
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );
                }

                if level_mode == 2 || current_gamemode == GameMode::Wave {
                    for point in &player_trail {
                        if point.x - draw_world_offset > -10.0 {
                            draw_circle(
                                point.x - draw_world_offset,
                                point.y + draw_cam_y,
                                5.0,
                                if level_mode != 2 {
                                    Color::from_rgba(0, 0, 255, 255)
                                } else {
                                    LIME
                                }
                            );
                        }
                    }
                }

                if debug_mode {
                    playing::hitboxes::hitbox_draw(
                        draw_centered_player,
                        draw_small_player,
                        &obj_grid,
                        draw_world_offset,
                        draw_cam_y
                    );
                }
            }

            GameState::CreatorMenu => {
                back_button.draw(false, None, 1.0, false, &font);
                editor_keybinds_button.draw(false, None, 1.0, false, &font);
                clear_level_button.draw(false, None, 1.0, false, &font);
                if clear_level_confirmation_timer > 0.0 {
                    let prompt = if clear_level_deleted_message {
                        "Level Deleted"
                    } else {
                        "Click again to delete level"
                    };
                    let prompt_size = measure_text(prompt, Some(&font), 20, 1.0);
                    draw_text_ex(
                        prompt,
                        clear_level_button.rect.x + (clear_level_button.rect.w - prompt_size.width) / 2.0,
                        clear_level_button.rect.y - 10.0,
                        TextParams {
                            font: Some(&font),
                            font_size: 20,
                            color: if clear_level_deleted_message { RED } else { WHITE },
                            ..Default::default()
                        },
                    );
                }
                featured_button.draw(false, None, 1.0, false, &font);
                create_button.draw(false, None, 1.0, false, &font);
                search_button.draw(false, None, 1.0, false, &font);
                level_packs_button.draw(false, None, 1.0, false, &font);
            }

            GameState::Editor => {
                // Draws the background
                for i in -1..2 {
                    draw_texture_ex(
                        &default_bg,
                        (i * 1920) as f32 - (cam_pos_x % 1920.0),
                        0.0,
                        cc_1001,
                        DrawTextureParams {
                            dest_size: None,
                            source: None,
                            rotation: 0.0,
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );
                }

                // Draws the ground
                for i in -1..game_width() as i32 / 160 + 2 {
                    draw_texture_ex(
                        &grnd_texture,
                        i as f32 * 155.0 - (cam_pos_x*5.0 % 155.0),
                        game_height() / 1.15 + cam_pos_y * 5.0 - 7.0,
                        cc_1002,
                        DrawTextureParams {
                            dest_size: Some(vec2(
                                160.0,
                                160.0
                            )),
                            source: None,
                            rotation: 0.0,
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );
                }

                let mut draw_order: Vec<&ObjectStruct> = obj_grid.iter().collect();
                draw_order.sort_by_key(|object| if object.layer == 0 { -1 } else { object.layer });
                for object in draw_order {
                    let obj_y = (game_height() / 1.15 - 25.0) + (object.y as f32 - 500.0);

                    let cull_texture: &Texture2D = &obj_types[&(object.id)].texture;
                    let cull_scale: f32 = if matches!(object.id, 17 | 18 | 19 | 20) { 0.1 } else { 0.05 };
                    let cull_w: f32 = cull_texture.width() * cull_scale;
                    let cull_h: f32 = cull_texture.height() * cull_scale;
                    let cull_x: f32 = object.x as f32 - if object.id == 8 || object.id == 9 || object.id == 24 || object.id == 25 { 40.0 } else { 0.0 } - cam_pos_x * 5.0;
                    let cull_y: f32 = obj_y + cam_pos_y * 5.0;
                    if !is_on_design_canvas(cull_x + cull_w / 2.0, cull_y + cull_h / 2.0, cull_w, cull_h) {
                        continue;
                    }

                    let rotation_f32: f32 = object.rotation as f32;
                    draw_texture_ex(
                        &obj_types[&(object.id)].texture,
                        object.x as f32 - if object.id == 8 || object.id == 9 || object.id == 24 || object.id == 25 { 40.0 } else { 0.0 } - cam_pos_x * 5.0,
                        obj_y + cam_pos_y * 5.0,
                        if object.selected { GREEN } else if object.hide != 0 { Color::from_rgba(0, 0, 0, 0) } else { WHITE },
                        DrawTextureParams {
                            dest_size: Some(vec2(
                                obj_types[&(object.id)].texture.width() * if object.id == 17
                                || object.id == 18
                                || object.id == 19
                                || object.id == 20 {
                                    0.1
                                } else {
                                    0.05
                                },
                                obj_types[&(object.id)].texture.height() * if object.id == 17
                                || object.id == 18
                                || object.id == 19
                                || object.id == 20 {
                                    0.1
                                } else {
                                    0.05
                                }
                            )),
                            source: None,
                            rotation: rotation_f32.to_radians(),
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );

                    if debug_mode {
                        draw_circle(
                            object.x as f32 - cam_pos_x * 5.0 + grid_size as f32 / 2.0,
                            obj_y + cam_pos_y * 5.0 + grid_size as f32 / 2.0,
                            5.0,
                            RED
                        );
                    }
                }

                for point in &player_trail {
                    if point.x - cam_pos_x * 5.0 > -10.0
                    && point.x - cam_pos_x * 5.0 < game_width() + 10.0 {
                        draw_circle(point.x - cam_pos_x * 5.0, point.y + cam_pos_y * 5.0, 5.0, LIME);
                    }
                }

                draw_rectangle(
                    0.0,
                    game_height() - 200.0,
                    game_width(),
                    200.0,
                    Color::from_rgba(10, 10, 10, 100)
                );

                draw_line(
                    200.0,
                    game_height() - 200.0,
                    200.0,
                    game_height(),
                    3.0,
                    WHITE
                );

                for object in &obj_types {
                    if current_tab == 1 {
                        object.1.button.draw(
                            true,
                            Some(&&object.1.texture),
                            0.04,
                            true,
                            &font
                        );
                    }
                }

                if current_tab == 2 {
                    draw_text_pro(
                        "Click on an object to select it!",
                        game_width() / 2.0 - measure_text_ex("Click on an object to select it!", 20, &font) / 2.0 + 50.0,
                        game_height() - 100.0,
                        20,
                        WHITE,
                        &font
                    );
                }

                draw_text_pro(
                    &format!("Selected Object: {}", obj_types[&(current_obj)].name),
                    10.0,
                    30.0,
                    20,
                    WHITE,
                    &font
                );

                draw_text_pro(
                    &format!("Objects: {}", obj_grid.len()),
                    10.0,
                    70.0,
                    20,
                    WHITE,
                    &font
                );

                if debug_mode {
                    draw_text_pro(
                        &format!("Cam x: {}", cam_pos_x),
                        10.0,
                        70.0,
                        20,
                        GREEN,
                        &font
                    );

                    draw_text_pro(
                        &format!("Cam y: {}", cam_pos_y),
                        10.0,
                        110.0,
                        20,
                        GREEN,
                        &font
                    );

                    draw_text_pro(
                        &format!("Snapped x: {}", snapped_x),
                        10.0,
                        150.0,
                        20,
                        GREEN,
                        &font
                    );

                    draw_text_pro(
                        &format!("Snapped y: {}", snapped_y),
                        10.0,
                        190.0,
                        20,
                        GREEN,
                        &font
                    );

                    let correct_snapped_y = (game_height() / 1.15 - 25.0) + (snapped_y as f32 - 500.0) as f32;
                    draw_rectangle_lines(
                        snapped_x as f32 - cam_pos_x * 5.0,
                        correct_snapped_y + cam_pos_y * 5.0,
                        grid_size as f32,
                        grid_size as f32,
                        2.0,
                        WHITE
                    );

                    draw_rectangle(
                        game_mouse_position().0 - grid_size as f32 / 2.0,
                        game_mouse_position().1 - grid_size as f32 / 2.0,
                        grid_size as f32,
                        grid_size as f32,
                        Color::from_rgba(0, 255, 0, 150)
                    );
                }

                editor_back_button.draw(false, None, 1.0, false, &font);
                editor_save_button.draw(false, None, 1.0, false, &font);
                editor_options_button.draw(false, None, 1.0, false, &font);
                editor_upload_button.draw(false, None, 1.0, false, &font);
                edit_obj_button.draw(false, None, 1.0, false, &font);
                no_touch_button.draw(false, None, 1.0, false, &font);
                hide_button.draw(false, None, 1.0, false, &font);
                build_tab_button.draw(false, None, 1.0, false, &font);
                edit_tab_button.draw(false, None, 1.0, false, &font);
                editor_playtest_button.draw(false, None, 1.0, false, &font);
                object_layer_textbox.draw(&font);
            }

            GameState::LevelComplete => {
                draw_texture_ex(
                    &default_bg_no_gradient,
                    -50.0,
                    -75.0,
                    Color::from_rgba(0, 50, 0, 255),
                    DrawTextureParams {
                        dest_size: Some(Vec2 {
                            x: default_bg_no_gradient.width() * game_width() as f32 * 0.0008,
                            y: default_bg_no_gradient.height() * game_width() as f32 * 0.0008
                        }),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                draw_text_pro(
                    "Level Complete!",
                    game_width() / 2.0 - measure_text_ex("Level Complete!", 40, &font) / 2.0,
                    (game_height() / 2.0) - 20.0,
                    40,
                    menu_text_color,
                    &font
                );

                back_button.draw(false, None, 1.0, false, &font);
            }

            GameState::LevelSettings => {
                if level_options_type == 1 {
                    official_song_button.draw(false, None, 1.0, false, &font);
                    newgrounds_song_button.draw(false, None, 1.0, false, &font);

                    if current_song_type == 1 {
                        song_id_textbox.draw(&font);
                        let label = if newgrounds_loading {
                            "Downloading song...".to_string()
                        } else if !newgrounds_status.is_empty() {
                            newgrounds_status.clone()
                        } else {
                            downloaded_song_label(&songs_dir, &current_song)
                                .unwrap_or_else(|| "N/A (Not downloaded)".to_string())
                        };
                        let color = if label.starts_with("N/A") || newgrounds_loading { GRAY } else { WHITE };
                        draw_text_pro(
                            &label,
                            game_width() / 2.0 - measure_text_ex(&label, 20, &font) / 2.0,
                            game_height() - 30.0,
                            20,
                            color,
                            &font
                        );
                    } else {
                        draw_text_pro(
                            &main_levels[current_song_index as usize].name,
                            game_width() / 2.0 - measure_text_ex(&main_levels[current_song_index as usize].name, 30, &font) / 2.0,
                            game_height() - 30.0,
                            30,
                            WHITE,
                            &font
                        );
                    }
                }

                editor::draw_color_preview_boxes(
                    &bg_red_textbox.input,
                    &bg_green_textbox.input,
                    &bg_blue_textbox.input,
                    &grnd_red_textbox.input,
                    &grnd_green_textbox.input,
                    &grnd_blue_textbox.input,
                    level_options_type
                );

                bg_red_textbox.draw(&font);
                bg_green_textbox.draw(&font);
                bg_blue_textbox.draw(&font);

                if level_options_type == 1 {
                    grnd_red_textbox.draw(&font);
                    grnd_green_textbox.draw(&font);
                    grnd_blue_textbox.draw(&font);
                }

                if level_options_type == 2 {
                    bg_color_button.draw(false, None, 1.0, false, &font);
                    grnd_color_button.draw(false, None, 1.0, false, &font);
                }

                back_button.draw(false, None, 1.0, false, &font);

                if level_options_type == 1 {
                    plat_classic_button.draw(false, None, 1.0, false, &font);
                }
            }

            GameState::SearchPage => {
                draw_text_pro(
                    "Level Search",
                    game_width() as f32 / 2.0 - measure_text_ex("Level Search", 40, &font) / 2.0,
                    120.0 + game_height() as f32 / 7.0,
                    40,
                    menu_text_color,
                    &font
                );

                if show_level_not_found {
                    draw_text_pro(
                        &level_download_response,
                        game_width() / 2.0 - measure_text_ex(&level_download_response, 30, &font) / 2.0,
                        (game_height() / 2.0) + 300.0,
                        30,
                        WHITE,
                        &font
                    );
                }

                back_button.draw(false, None, 1.0, false, &font);
                level_download_button.draw(false, None, 1.0, false, &font);
                search_name_button.draw(false, None, 1.0, false, &font);
                search_author_button.draw(false, None, 1.0, false, &font);
                recent_button.draw(false, None, 1.0, false, &font);
                most_downloads_button.draw(false, None, 1.0, false, &font);
                most_likes_button.draw(false, None, 1.0, false, &font);
                level_id_textbox.draw(&font);
            }

            GameState::LevelPage => {
                draw_text_pro(
                    &online_level_name,
                    game_width() / 2.0 - measure_text_ex(&online_level_name, 30, &font) / 2.0,
                    150.0,
                    30,
                    WHITE,
                    &font
                );

                draw_rectangle(
                    game_width() / 2.0 - 394.0,
                    game_height() / 2.0 + 100.0,
                    789.0,
                    50.0,
                    Color::from_rgba(
                        50,
                        50,
                        50,
                        100
                    )
                );

                draw_text_pro(
                    &online_level_desc,
                    game_width() / 2.0 - measure_text_ex(&online_level_desc, 20, &font) / 2.0,
                    game_height() / 2.0 + 100.0 + 35.0,
                    20,
                    WHITE,
                    &font
                );

                draw_text_pro(
                    &online_level_likes,
                    565.0,
                    game_height() as f32 / 2.0 + 300.0,
                    20,
                    WHITE,
                    &font
                );

                draw_text_pro(
                    &online_level_dislikes,
                    695.0,
                    game_height() as f32 / 2.0 + 300.0,
                    20,
                    WHITE,
                    &font
                );

                let weird_vec2_idk: Vec2 = if online_level_diff == 0 { Vec2::new(10.0, 60.0) } else { Vec2::new(-50.0, 0.0) };
                draw_texture_ex(
                    &difficulties[online_level_diff as usize],
                    weird_vec2_idk.x,
                    weird_vec2_idk.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            difficulties[online_level_diff as usize].width() * if online_level_diff == 0 { 0.3 } else { 0.2 },
                            difficulties[online_level_diff as usize].height() * if online_level_diff == 0 { 0.3 } else { 0.2 }
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                let mut download_count_y_placement: u16 = 300;
                if online_level_rated {
                    download_count_y_placement = 340;
                    draw_text_pro(
                        &format!("{}", online_level_diff),
                        175.0,
                        300.0,
                        30,
                        WHITE,
                        &font
                    );

                    draw_texture_ex(
                        &star_texture,
                        30.0,
                        175.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(
                                star_texture.width() * 0.13,
                                star_texture.height() * 0.13
                            )),
                            source: None,
                            rotation: 0.0,
                            flip_x: false,
                            flip_y: false,
                            pivot: None
                        }
                    );
                }

                draw_text_pro(
                    &format!("{}", online_level_downloads),
                    175.0,
                    download_count_y_placement.into(),
                    20,
                    WHITE,
                    &font
                );

                draw_texture_ex(
                    &downloads_texture,
                    120.0,
                    (download_count_y_placement - 30).into(),
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            star_texture.width() * 0.02,
                            star_texture.height() * 0.02
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                draw_text_pro(
                    &online_level_creator,
                    game_width() / 2.0 - measure_text_ex(&online_level_creator, 50, &font) / 2.0,
                    80.0,
                    50,
                    WHITE,
                    &font
                );

                back_button.draw(false, None, 1.0, false, &font);
                level_play_button.draw(false, None, 1.0, false, &font);

                if let Some(song_id) = &online_song_id {
                    let song_missing = downloaded_song_label(&songs_dir, song_id).is_none();

                    if newgrounds_loading {
                        draw_centered_text("Downloading song...", game_height() / 2.0 - 80.0, 20, GRAY, &font);
                    } else if !newgrounds_status.is_empty() {
                        draw_centered_text(&newgrounds_status, game_height() / 2.0 - 80.0, 20, GRAY, &font);
                    } else if let Some(label) = downloaded_song_label(&songs_dir, song_id) {
                        draw_centered_text(&label, game_height() / 2.0 - 80.0, 20, WHITE, &font);
                    }

                    if song_missing {
                        level_download_song_button.draw(false, None, 1.0, newgrounds_loading, &font);
                    }

                    if song_missing && !level_song_skip_armed && !newgrounds_loading && newgrounds_status.is_empty() {
                        draw_centered_text("N/A (Not downloaded)", game_height() / 2.0 - 80.0, 20, GRAY, &font);
                    }

                    if song_missing && level_song_skip_armed && !newgrounds_loading {
                        draw_centered_text("You don't have the song downloaded.", game_height() / 2.0 - 120.0, 16, WHITE, &font);
                        draw_centered_text("Press play again if you would like to skip.", game_height() / 2.0 - 98.0, 16, WHITE, &font);
                    }
                }
                like_button.draw(
                    true,
                    Some(&&like_texture),
                    0.07,
                    false,
                    &font
                );
                dislike_button.draw(
                    true,
                    Some(&&dislike_texture),
                    0.07,
                    false,
                    &font
                );

                if is_mod {
                    rate_level_button.draw(
                        false,
                        None,
                        0.3,
                        false,
                        &font
                    );
                }

                if !level_rating_response.is_empty() {
                    draw_text_pro(
                        &level_rating_response,
                        game_width() / 2.0 - measure_text_ex(&level_rating_response, 20, &font) / 2.0,
                        game_height() / 2.0 + 330.0,
                        20,
                        WHITE,
                        &font
                    );
                }
            }

            GameState::AccountPage => {
                draw_text_pro(
                    &login_response,
                    game_width() / 2.0 - measure_text_ex(&login_response, 20, &font) / 2.0,
                    200.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    &mod_req_response,
                    10.0,
                    game_height() - 110.0,
                    20,
                    menu_text_color,
                    &font
                );

                back_button.draw(false, None, 1.0, false, &font);
                login_button.draw(false, None, 1.0, false, &font);
                password_show_hide_button.draw(false, None, 1.0, false, &font);
                register_button.draw(false, None, 1.0, false, &font);
                mod_req_button.draw(false, None, 1.0, false, &font);
                username_textbox.draw(&font);

                if show_password_input_content {
                    password_textbox.draw(&font);
                } else {
                    let masked = "*".repeat(password_textbox.input.chars().count());
                    let real_password = std::mem::replace(&mut password_textbox.input, masked);
                    password_textbox.draw(&font);
                    password_textbox.input = real_password;
                }
            }

            GameState::LevelUpload => {
                draw_text_pro(
                    &level_upload_response,
                    game_width() / 2.0 - measure_text_ex(&level_upload_response, 20, &font) / 2.0,
                    100.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_texture_ex(
                    &difficulties[current_difficulty as usize],
                    game_width() / 2.0 - 200.0,
                    -30.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            400.0,
                            400.0
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                back_button.draw(false, None, 1.0, false, &font);
                upload_button.draw(false, None, 1.0, false, &font);
                level_name_textbox.draw(&font);
                level_desc_textbox.draw(&font);
            }

            GameState::EditorKeybinds => {
                back_button.draw(false, None, 1.0, false, &font);

                draw_text_pro(
                    "Use WASD to move objects one gridspace",
                    game_width() / 2.0 - measure_text_ex("Use WASD to move objects one gridspace!", 20, &font) / 2.0,
                    200.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    "Use Shift + WASD to move objects off grid",
                    game_width() / 2.0 - measure_text_ex("Use Shift + WASD to move objects off grid!", 20, &font) / 2.0,
                    250.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    "Use Q and E to rotate objects 90 degrees",
                    game_width() / 2.0 - measure_text_ex("Use Q and E to rotate objects 90 degrees", 20, &font) / 2.0,
                    300.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    "Use Ctrl + D to duplicate objects",
                    game_width() / 2.0 - measure_text_ex("Use Ctrl + D to duplicate objects", 20, &font) / 2.0,
                    350.0,
                    20,
                    menu_text_color,
                    &font
                );

                draw_text_pro(
                    "Use Alt + D to deselect all objects",
                    game_width() / 2.0 - measure_text_ex("Use Alt + D to deselect all objects", 20, &font) / 2.0,
                    400.0,
                    20,
                    menu_text_color,
                    &font
                );
            }

            GameState::ChatMenu => {
                back_button.draw(false, None, 1.0, false, &font);
                send_chat_button.draw(false, None, 1.0, false, &font);
                chat_textbox.draw(&font);

                if debug_mode {
                    draw_text_pro(
                        &send_chat_response,
                        20.0,
                        115.0,
                        20,
                        GREEN,
                        &font
                    );
                }

                let lines: Vec<&str> = chats.split('\n').collect();
                let font_size = 20;
                let mut y = 100.0;

                for line in lines {
                    draw_text_pro(
                        line,
                        game_width() / 2.0 - measure_text_ex(line, font_size, &font) / 2.0,
                        y,
                        font_size,
                        menu_text_color,
                        &font
                    );
                    y += font_size as f32 + 20.0;
                }
            }

            GameState::LevelPacksMenu => {
                let viewport_y = 125.0;
                let viewport_height = game_height() - viewport_y - 25.0;
                let row_height = 90.0;
                let row_gap = 14.0;
                draw_text_pro(
                    if level_packs_loading { "Loading level packs..." }
                    else if level_packs.is_empty() { "No level packs found" }
                    else { "Level Packs" },
                    180.0,
                    95.0,
                    25,
                    menu_text_color,
                    &font,
                );

                for (index, pack) in level_packs.iter().enumerate() {
                    let y = viewport_y + index as f32 * (row_height + row_gap) - level_packs_scroll;
                    if y + row_height < viewport_y || y > viewport_y + viewport_height {
                        continue;
                    }

                    draw_rectangle(170.0, y, game_width() - 210.0, row_height, GRAY);
                    draw_rectangle_lines(170.0, y, game_width() - 210.0, row_height, 10.0, BLACK);
                    draw_texture_ex(
                        &difficulties[pack.difficulty as usize],
                        70.0,
                        y - 110.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(300.0, 300.0)),
                            ..Default::default()
                        },
                    );
                    draw_text_pro(
                        &pack.name,
                        280.0,
                        y + 54.0,
                        25,
                        BLACK,
                        &font,
                    );
                    if let Some(button) = level_pack_play_buttons.get(index) {
                        button.draw(false, None, 1.0, false, &font);
                    }
                }

                if let Some(error) = &level_pack_view_error {
                    draw_text_pro(error, 180.0, 115.0, 15, RED, &font);
                } else if level_pack_view_request.is_some() {
                    draw_text_pro("Loading pack...", 180.0, 115.0, 15, menu_text_color, &font);
                }

                back_button.draw(false, None, 1.0, false, &font);
            }

            GameState::LevelList => {
                let viewport_y = 125.0;
                let viewport_height = game_height() - viewport_y - 25.0;
                let row_height = 120.0;
                let row_gap = 14.0;
                draw_text_pro(
                    if level_list_loading { "Loading levels..." }
                    else if level_list.is_empty() { "No levels found" }
                    else { "Levels" },
                    180.0,
                    95.0,
                    25,
                    menu_text_color,
                    &font,
                );

                for (index, level) in level_list.iter().enumerate() {
                    let y = viewport_y + index as f32 * (row_height + row_gap) - level_list_scroll;
                    if y + row_height < viewport_y || y > viewport_y + viewport_height {
                        continue;
                    }

                    draw_rectangle(170.0, y, game_width() - 210.0, row_height, GRAY);
                    draw_rectangle_lines(170.0, y, game_width() - 210.0, row_height, 10.0, BLACK);
                    draw_texture_ex(
                        &difficulties[level.difficulty as usize],
                        70.0,
                        y - 105.0,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(300.0, 300.0)),
                            ..Default::default()
                        },
                    );
                    draw_text_pro(&level.name, 300.0, y + 52.0, 21, BLACK, &font);
                    draw_text_pro(&level.creator, 300.0, y + 80.0, 14, BLACK, &font);

                    // Match LevelPage: rated levels show the difficulty number and star.
                    if level.rated {
                        draw_text_pro(&level.difficulty.to_string(), 230.0, y + 110.0, 19, BLACK, &font);
                        draw_texture_ex(
                            &star_texture,
                            120.0,
                            y + 16.0,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(star_texture.width() * 0.1, star_texture.height() * 0.1)),
                                ..Default::default()
                            },
                        );
                    }

                    if let Some(button) = level_list_buttons.get(index) {
                        button.draw(false, None, 1.0, false, &font);
                    }
                }

                back_button.draw(false, None, 1.0, false, &font);
            }

            GameState::LevelRateMenu => {
                back_button.draw(false, None, 1.0, false, &font);
                submit_rate_button.draw(false, None, 1.0, false, &font);
                rate_level_textbox.draw(&font);

                draw_texture_ex(
                    &difficulties[current_difficulty as usize],
                    game_width() / 2.0 - 200.0,
                    50.0,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(
                            400.0,
                            400.0
                        )),
                        source: None,
                        rotation: 0.0,
                        flip_x: false,
                        flip_y: false,
                        pivot: None
                    }
                );

                draw_text_pro(
                    &level_rate_response,
                    game_width() as f32 / 2.0 - measure_text_ex(&level_rate_response, 30, &font) / 2.0,
                    120.0,
                    30,
                    menu_text_color,
                    &font
                );
            }
        }

        next_frame_time += 1.0 / MAX_FPS;
        let now: f64 = frame_clock.elapsed().as_secs_f64();
        if now < next_frame_time {
            if next_frame_time - now > 0.001 {
                std::thread::sleep(std::time::Duration::from_secs_f64(next_frame_time - now - 0.001));
            }
            while frame_clock.elapsed().as_secs_f64() < next_frame_time {
                std::hint::spin_loop();
            }
        } else if now - next_frame_time > 1.0 / MAX_FPS {
            next_frame_time = now;
        }

        next_frame().await;
    }

    let mut save_string = format!(
        "stars:{};user:{};pass:{};;;",

        stars,
        username,
        password
    );

    // Keep the legacy section limited to levels through Foundry. Older
    // clients read this section positionally and can crash on extra entries.
    for (saving_index, main_level) in main_levels.iter().take(5).enumerate() {
        if main_level.completed {
            save_string.push_str(&format!("{}:1;", saving_index));
        } else {
            save_string.push_str(&format!("{}:0;", saving_index));
        }
    }

    save_string.push_str(";;0;");
    for id in online_levels_beaten.iter().skip(1) {
        save_string.push_str(&format!("{};", id));
    }

    save_string.pop();

    // Keep post-Foundry completions outside save.txt so older clients cannot
    // erase them when they rewrite their save.
    let mut new_completions = String::new();
    for main_level in main_levels.iter().skip(5) {
        new_completions.push(if main_level.completed { '1' } else { '0' });
    }

    let _ = std::fs::write(&save_path, save_string);
    let _ = std::fs::write(&new_completions_path, new_completions);
}
