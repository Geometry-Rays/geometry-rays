use macroquad::prelude::*;
use image::ImageReader;

use crate::types::*;

pub fn parse_level_packs_response(response: &str) -> Vec<LevelPack> {
    let response = response.trim();
    if response.is_empty() || response == "No packs found!" || response == "invalid_request" {
        return Vec::new();
    }

    response
        .split(';')
        .filter_map(|entry| {
            let mut fields = entry.splitn(3, ':');
            let id = fields.next()?.trim();
            let name = fields.next()?.trim();
            let difficulty = fields.next()?.trim().parse::<u8>().ok()?;

            if id.is_empty() || name.is_empty() || difficulty > 10 {
                return None;
            }

            Some(LevelPack { id: id.to_string(), name: name.to_string(), difficulty })
        })
        .collect()
}

pub fn parse_level_list_response(response: &str) -> Vec<OnlineLevelSummary> {
    let response = response.trim();
    if response.is_empty() || response == "invalid_request" || response == "Level pack doesn't exist!" {
        return Vec::new();
    }

    response
        .split(';')
        .filter_map(|entry| {
            let mut fields = entry.splitn(6, ':');
            let id = fields.next()?.trim();
            let name = fields.next()?.trim();
            let creator = fields.next()?.trim();
            let difficulty = fields.next()?.trim().parse::<u8>().ok()?;
            let rated = fields.next()?.trim() != "0";

            if id.is_empty() || name.is_empty() || difficulty > 10 {
                return None;
            }

            Some(OnlineLevelSummary {
                id: id.to_string(),
                name: name.to_string(),
                creator: creator.to_string(),
                difficulty,
                rated,
            })
        })
        .collect()
}

// The game is always rendered inside a 16:9 canvas. If the window isn't 16:9
// the canvas is centered and the leftover space becomes black bars, so the
// layout never stretches and the aspect ratio never changes.
pub const GAME_ASPECT_RATIO: f32 = 16.0 / 9.0;

// Everything in the game (buttons, text, spacing, gameplay) is laid out at
// this design resolution and then scaled onto the canvas, so the UI grows and
// shrinks with the window instead of overlapping in a small window.
pub const GAME_DESIGN_WIDTH: f32 = 1280.0;
pub const GAME_DESIGN_HEIGHT: f32 = GAME_DESIGN_WIDTH / GAME_ASPECT_RATIO;

pub fn game_canvas() -> Rect {
    fit_canvas(screen_width(), screen_height())
}

fn fit_canvas(window_width: f32, window_height: f32) -> Rect {
    let mut canvas_width = window_width;
    let mut canvas_height = window_width / GAME_ASPECT_RATIO;

    if canvas_height > window_height {
        canvas_height = window_height;
        canvas_width = window_height * GAME_ASPECT_RATIO;
    }

    let canvas_width = canvas_width.floor().max(1.0);
    let canvas_height = canvas_height.floor().max(1.0);

    Rect::new(
        ((window_width - canvas_width) / 2.0).floor(),
        ((window_height - canvas_height) / 2.0).floor(),
        canvas_width,
        canvas_height
    )
}

// Width of the game in design units. Use this instead of screen_width().
pub fn game_width() -> f32 {
    GAME_DESIGN_WIDTH
}

// Height of the game in design units. Use this instead of screen_height().
pub fn game_height() -> f32 {
    GAME_DESIGN_HEIGHT
}

pub fn game_mouse_position() -> (f32, f32) {
    mouse_to_game(mouse_position(), game_canvas())
}

fn mouse_to_game(mouse: (f32, f32), canvas: Rect) -> (f32, f32) {
    let scale = canvas.w / GAME_DESIGN_WIDTH;

    ((mouse.0 - canvas.x) / scale, (mouse.1 - canvas.y) / scale)
}

// Camera that draws in canvas space and clips the game to the canvas, which is
// what makes the black bars around the game.
pub fn game_camera() -> Camera2D {
    canvas_camera(game_canvas(), screen_dpi_scale())
}

pub const GAMEPLAY_ZOOM: f32 = 1.5;

const GAMEPLAY_ANCHOR_X: f32 = 200.0;

pub fn gameplay_camera() -> Camera2D {
    canvas_camera_zoomed(
        game_canvas(),
        screen_dpi_scale(),
        GAMEPLAY_ZOOM,
        vec2(GAMEPLAY_ANCHOR_X, GAME_DESIGN_HEIGHT / 1.15)
    )
}

// The part of the design space that gameplay_camera() actually shows
pub fn gameplay_view() -> Rect {
    let anchor = vec2(GAMEPLAY_ANCHOR_X, GAME_DESIGN_HEIGHT / 1.15);

    Rect::new(
        anchor.x - anchor.x / GAMEPLAY_ZOOM,
        anchor.y - anchor.y / GAMEPLAY_ZOOM,
        GAME_DESIGN_WIDTH / GAMEPLAY_ZOOM,
        GAME_DESIGN_HEIGHT / GAMEPLAY_ZOOM
    )
}

// Whether something drawn at x, y could be visible. Uses a circle around it so
// the answer is right for any rotation.
pub fn is_in_view(view: Rect, x: f32, y: f32, size: Vec2) -> bool {
    let radius = size.length() / 2.0;
    let center = vec2(x, y) + size / 2.0;

    center.x + radius >= view.x
        && center.x - radius <= view.x + view.w
        && center.y + radius >= view.y
        && center.y - radius <= view.y + view.h
}

// Loads a texture with mipmaps. The game's textures are huge compared to the
// size they're drawn at (800x800 drawn at 40x40), and without mipmaps that is
// really slow on weaker GPUs and makes objects shimmer while they move.
pub async fn load_game_texture(path: &str) -> Result<Texture2D, macroquad::Error> {
    let texture = load_texture(path).await?;
    let id = texture.raw_miniquad_id();

    // SAFETY: only called from the main thread, and the context isn't kept
    let ctx = unsafe { get_internal_gl().quad_context };
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(
        id,
        miniquad::FilterMode::Linear,
        miniquad::MipmapFilterMode::Linear
    );

    Ok(texture)
}

// Fixes two things NVIDIA's Linux driver does by default that make the game lag.
// Other drivers ignore these variables, and ones the player set are kept.
//
// SAFETY: has to be called before the window is created (the driver only reads
// these when OpenGL loads) and before any other threads exist.
#[cfg(target_os = "linux")]
pub unsafe fn setup_nvidia_vsync() {
    let set_default = |name: &str, value: &str| {
        if std::env::var_os(name).is_none() {
            unsafe { std::env::set_var(name, value) };
        }
    };

    // The driver queues up finished frames, so inputs show up a frame late
    set_default("__GL_MaxFramesAllowed", "1");

    // With multiple monitors the driver can sync to the wrong one, and if their
    // refresh rates differ even slightly, frames get skipped and shown twice
    let monitors = std::process::Command::new("xrandr").arg("--current").output();
    if let Ok(monitors) = monitors
    && let Some(name) = primary_monitor(&String::from_utf8_lossy(&monitors.stdout)) {
        set_default("__GL_SYNC_DISPLAY_DEVICE", name);
    }
}

// Finds the name of the primary monitor in xrandr's output
#[cfg(target_os = "linux")]
fn primary_monitor(xrandr_output: &str) -> Option<&str> {
    xrandr_output
        .lines()
        .find(|line| line.contains(" connected primary "))?
        .split_whitespace()
        .next()
}

// Measured frame times wobble by a few milliseconds even when the monitor shows
// frames perfectly evenly, and moving the level by the raw value looks like
// stutter. This evens out that wobble, but never ends up more than half a frame
// away from real time, so the game can't visibly speed up or slow down.
pub struct FrameSmoother {
    // The last few raw frame times
    recent: [f32; 16],
    next: usize,
    // Real time that hasn't been handed out yet (negative if ahead)
    debt: f32
}

impl FrameSmoother {
    // Bigger differences than this are dropped frames, not wobble
    const MAX_WOBBLE: f32 = 0.25;

    pub fn new() -> Self {
        Self { recent: [0.0; 16], next: 0, debt: 0.0 }
    }

    pub fn smooth(&mut self, delta_time: f32) -> f32 {
        self.recent[self.next] = delta_time;
        self.next = (self.next + 1) % self.recent.len();

        // Averages only the middle half, so a dropped frame can't affect it and
        // make the normal frames after it run too fast
        let mut sorted = self.recent;
        sorted.sort_unstable_by(f32::total_cmp);
        let typical = sorted[4..12].iter().sum::<f32>() / 8.0;

        let smoothed = typical + (self.debt + delta_time - typical) * 0.05;
        let debt = self.debt + delta_time - smoothed;

        if (delta_time - typical).abs() > typical * Self::MAX_WOBBLE
        || debt.abs() > typical * 0.5 {
            return self.catch_up(delta_time);
        }

        self.debt = debt;
        smoothed
    }

    // Hands out this frame's real time plus everything still owed
    fn catch_up(&mut self, delta_time: f32) -> f32 {
        let owed = delta_time + self.debt;
        self.debt = owed.min(0.0);
        owed.max(0.0)
    }
}

fn canvas_camera(canvas: Rect, dpi_scale: f32) -> Camera2D {
    canvas_camera_zoomed(
        canvas,
        dpi_scale,
        1.0,
        vec2(GAME_DESIGN_WIDTH / 2.0, GAME_DESIGN_HEIGHT / 2.0)
    )
}

fn canvas_camera_zoomed(
    canvas: Rect,
    dpi_scale: f32,
    zoom: f32,
    anchor: Vec2
) -> Camera2D {
    let center = vec2(GAME_DESIGN_WIDTH / 2.0, GAME_DESIGN_HEIGHT / 2.0);

    let target = anchor - (anchor - center) / zoom;

    Camera2D {
        target,
        // macroquad flips the Y axis of on screen 2D cameras, so a positive
        // zoom here keeps Y going down and puts the origin in the top left
        // corner of the canvas, just like the default camera
        zoom: vec2(
            2.0 / GAME_DESIGN_WIDTH * zoom,
            2.0 / GAME_DESIGN_HEIGHT * zoom
        ),
        offset: Vec2::ZERO,
        rotation: 0.0,
        render_target: None,
        viewport: Some((
            (canvas.x * dpi_scale).round() as i32,
            (canvas.y * dpi_scale).round() as i32,
            (canvas.w * dpi_scale).round() as i32,
            (canvas.h * dpi_scale).round() as i32
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW_SIZES: [(f32, f32); 6] = [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1080.0),
        (1920.0, 1200.0),
        (800.0, 600.0),
        (1000.0, 1000.0)
    ];

    #[test]
    fn canvas_is_always_sixteen_by_nine_and_fits_inside_the_window() {
        for (window_width, window_height) in WINDOW_SIZES {
            let canvas = fit_canvas(window_width, window_height);

            assert!(
                (canvas.w / canvas.h - GAME_ASPECT_RATIO).abs() < 0.01,
                "{}x{} gave a {}x{} canvas",
                window_width, window_height, canvas.w, canvas.h
            );

            assert!(canvas.w <= window_width);
            assert!(canvas.h <= window_height);
        }
    }

    #[test]
    fn canvas_is_centered_so_the_bars_are_even() {
        for (window_width, window_height) in WINDOW_SIZES {
            let canvas = fit_canvas(window_width, window_height);

            assert!((canvas.x * 2.0 + canvas.w - window_width).abs() <= 1.0);
            assert!((canvas.y * 2.0 + canvas.h - window_height).abs() <= 1.0);
        }
    }

    #[test]
    fn camera_stretches_the_design_space_over_the_canvas() {
        let camera = canvas_camera(Rect::new(160.0, 90.0, 1280.0, 720.0), 1.0);
        let matrix = camera.matrix();

        let top_left = matrix.transform_point3(vec3(0.0, 0.0, 0.0));
        let bottom_right = matrix.transform_point3(vec3(
            GAME_DESIGN_WIDTH,
            GAME_DESIGN_HEIGHT,
            0.0
        ));

        // The design space has to fill the whole canvas exactly
        assert!((top_left.x + 1.0).abs() < 1e-4);
        assert!((bottom_right.x - 1.0).abs() < 1e-4);

        // Y has to go down, so (0, 0) must be the top left corner
        assert!((top_left.y - 1.0).abs() < 1e-4);
        assert!((bottom_right.y + 1.0).abs() < 1e-4);
    }

    #[test]
    fn gameplay_zoom_keeps_the_player_and_ground_in_place() {
        let canvas = Rect::new(0.0, 0.0, GAME_DESIGN_WIDTH, GAME_DESIGN_HEIGHT);
        let anchor = vec2(GAMEPLAY_ANCHOR_X, GAME_DESIGN_HEIGHT / 1.15);

        let ui_matrix = canvas_camera(canvas, 1.0).matrix();
        let play_matrix = canvas_camera_zoomed(canvas, 1.0, GAMEPLAY_ZOOM, anchor).matrix();

        let ui_anchor = ui_matrix.transform_point3(vec3(anchor.x, anchor.y, 0.0));
        let play_anchor = play_matrix.transform_point3(vec3(anchor.x, anchor.y, 0.0));

        // The player/ground line must not move when the zoom kicks in
        assert!((ui_anchor.x - play_anchor.x).abs() < 1e-4);
        assert!((ui_anchor.y - play_anchor.y).abs() < 1e-4);

        // And things next to the anchor have to appear GAMEPLAY_ZOOM times bigger
        let ui_point = ui_matrix.transform_point3(vec3(anchor.x + 64.0, anchor.y, 0.0));
        let play_point = play_matrix.transform_point3(vec3(anchor.x + 64.0, anchor.y, 0.0));

        assert!(
            (play_point.x - play_anchor.x - (ui_point.x - ui_anchor.x) * GAMEPLAY_ZOOM).abs() < 1e-4
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_the_primary_monitor() {
        let monitors = "Screen 0: minimum 8 x 8, current 3286 x 1080\n\
            DVI-D-0 connected 1366x768+1920+312 (normal left) 609mm x 347mm\n   \
            1366x768 59.79*+\n\
            HDMI-0 connected primary 1920x1080+0+0 (normal left) 160mm x 90mm\n";

        assert_eq!(primary_monitor(monitors), Some("HDMI-0"));
        assert_eq!(primary_monitor("DP-1 disconnected primary (normal left)\n"), None);
        assert_eq!(primary_monitor(""), None);
    }

    #[test]
    fn gameplay_view_matches_the_gameplay_camera() {
        let canvas = Rect::new(0.0, 0.0, GAME_DESIGN_WIDTH, GAME_DESIGN_HEIGHT);
        let anchor = vec2(GAMEPLAY_ANCHOR_X, GAME_DESIGN_HEIGHT / 1.15);
        let matrix = canvas_camera_zoomed(canvas, 1.0, GAMEPLAY_ZOOM, anchor).matrix();
        let view = gameplay_view();

        let top_left = matrix.transform_point3(vec3(view.x, view.y, 0.0));
        let bottom_right = matrix.transform_point3(vec3(view.x + view.w, view.y + view.h, 0.0));

        assert!((top_left - vec3(-1.0, 1.0, top_left.z)).length() < 1e-4);
        assert!((bottom_right - vec3(1.0, -1.0, bottom_right.z)).length() < 1e-4);
    }

    #[test]
    fn only_things_outside_the_view_are_culled() {
        let view = Rect::new(0.0, 0.0, 100.0, 100.0);
        let size = vec2(40.0, 40.0);

        assert!(is_in_view(view, 50.0, 50.0, size));
        assert!(is_in_view(view, -39.0, 50.0, size));
        assert!(is_in_view(view, 99.0, 99.0, size));
        assert!(!is_in_view(view, -60.0, 50.0, size));
        assert!(!is_in_view(view, 50.0, 120.0, size));
    }

    #[test]
    fn frame_smoother_removes_jitter_but_keeps_real_time() {
        let mut smoother = FrameSmoother::new();
        let (mut real, mut smoothed) = (0.0_f32, 0.0_f32);

        for frame in 0..600 {
            let delta = 1.0 / 60.0 + if frame % 2 == 0 { 0.003 } else { -0.003 };
            let result = smoother.smooth(delta);
            real += delta;
            smoothed += result;

            if frame > 120 {
                assert!((result - 1.0 / 60.0).abs() < 0.0006, "{result}");
            }
        }
        assert!((real - smoothed).abs() < 0.01);

        // Hitches have to come through in full
        assert!(smoother.smooth(0.1) > 0.09);
    }

    #[test]
    fn dropped_frames_do_not_speed_the_game_up() {
        let frame = 1.0 / 60.0;

        for hitch in [0.022, 0.024, 0.03, 0.0333, 0.05, 0.1] {
            let mut smoother = FrameSmoother::new();
            for _ in 0..200 {
                smoother.smooth(frame);
            }

            smoother.smooth(hitch);
            for _ in 0..120 {
                let speed = smoother.smooth(frame) / frame;
                assert!((0.95..1.05).contains(&speed), "{speed}x after a {hitch}s frame");
            }
        }
    }

    #[test]
    fn frame_smoother_never_drifts_from_real_time() {
        let mut smoother = FrameSmoother::new();
        let mut drift = 0.0_f32;

        // Every switch between these frame rates, both ways
        let rates = [60.0, 30.0, 60.0, 48.0, 60.0, 75.0, 144.0, 45.0, 60.0, 240.0, 50.0];
        for rate in rates {
            for _ in 0..200 {
                let delta = 1.0 / rate;
                drift += delta - smoother.smooth(delta);
                assert!(drift.abs() < 0.02, "{drift}s off at {rate} fps");
            }
        }
    }

    #[test]
    fn mouse_position_maps_back_into_design_space() {
        let canvas = fit_canvas(1920.0, 1200.0);
        let scale = canvas.w / GAME_DESIGN_WIDTH;

        let game_position = mouse_to_game(
            (canvas.x + 10.0 * scale, canvas.y + 20.0 * scale),
            canvas
        );

        assert!((game_position.0 - 10.0).abs() < 1e-3);
        assert!((game_position.1 - 20.0).abs() < 1e-3);
    }

    #[test]
    fn sixteen_by_nine_windows_have_no_bars() {
        let canvas = fit_canvas(1920.0, 1080.0);

        assert_eq!(canvas.x, 0.0);
        assert_eq!(canvas.y, 0.0);
        assert_eq!(canvas.w, 1920.0);
        assert_eq!(canvas.h, 1080.0);
    }
}

pub fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

fn smoothing_factor(rate: f32, delta_time: f32) -> f32 {
    let decay_per_second = -60.0 * (1.0 - rate / 60.0).ln();
    1.0 - (-decay_per_second * delta_time).exp()
}

pub fn draw_text_pro(
    text: &str,
    x: f32,
    y: f32,
    size: u8,
    color: Color,
    font: &Font
) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size as u16,
            color: color,
            ..Default::default()
        }
    );
}

pub fn measure_text_ex(
    text: &str,
    size: u8,
    font: &Font
) -> f32 {
    measure_text(text, Some(font), size as u16, 1.0).width
}

impl Button {
    pub fn new<Fx, Fy, Fw, Fh>(
        x: Fx,
        y: Fy,
        width: Fw,
        height: Fh,
        text: &str,
        font_size: i32,
        is_disabled: bool
    ) -> Self
    where
        Fx: 'static + Fn() -> f32 + Clone,
        Fy: 'static + Fn() -> f32 + Clone,
        Fw: 'static + Fn() -> f32 + Clone,
        Fh: 'static + Fn() -> f32 + Clone,
    {
        let x_clone = x.clone();
        let y_clone = y.clone();
        let w_clone = width.clone();
        let h_clone = height.clone();
        let rect_fn = Box::new(move || {
            Rect::new(x_clone(), y_clone(), w_clone(), h_clone())
        });

        Button {
            rect: Rect::new(x(), y(), width(), height()),
            rect_fn,
            text: text.to_string(),
            font_size,
            base_color: WHITE,
            hover_scale: 1.0,
            press_offset: 0.0,
            is_pressed: false,
            animation_timer: 0.0,
            is_disabled: is_disabled,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        self.rect = (self.rect_fn)();

        let is_hovered = self.is_hovered();
        let is_pressed = is_hovered && is_mouse_button_down(MouseButton::Left);

        // Update hover animation
        let target_scale = if is_hovered { 1.1 } else { 1.0 };
        self.hover_scale += (target_scale - self.hover_scale) * smoothing_factor(12.0, delta_time);

        // Update press animation
        let target_offset = if is_pressed { 4.0 } else { 0.0 };
        self.press_offset += (target_offset - self.press_offset) * smoothing_factor(15.0, delta_time);

        // Update color animation
        if is_hovered {
            self.animation_timer = (self.animation_timer + delta_time * 8.0).min(1.0);
        } else {
            self.animation_timer = (self.animation_timer - delta_time * 8.0).max(0.0);
        }

        self.is_pressed = is_pressed;
    }

    pub fn draw(&self, use_image: bool, image: Option<&&Texture2D>, image_scale: f32, gray: bool, font: &Font) {
        let scale_offset_x = self.rect.w * (self.hover_scale - 1.0) * 0.5;
        let scale_offset_y = self.rect.h * (self.hover_scale - 1.0) * 0.5;

        let scaled_rect = Rect::new(
            self.rect.x - scale_offset_x,
            self.rect.y - scale_offset_y + self.press_offset,
            self.rect.w * self.hover_scale,
            self.rect.h * self.hover_scale,
        );

        // Draw main button body
        draw_rectangle(
            scaled_rect.x,
            scaled_rect.y,
            scaled_rect.w,
            scaled_rect.h,
            if self.is_disabled { BLACK } else if gray { GRAY } else { self.base_color },
        );

        // Old way of drawing button borders
        // d.draw_rectangle_lines(
        //     scaled_rect.x as i32,
        //     scaled_rect.y as i32,
        //     scaled_rect.width as i32,
        //     scaled_rect.height as i32,
        //     Color::new(0, 0, 0, 255),
        // );

        // Draw button borders
        draw_rectangle_lines(
            scaled_rect.x,
            scaled_rect.y,
            scaled_rect.w,
            scaled_rect.h,
            10.0,
            if self.is_disabled { WHITE } else { BLACK }
        );

        // d.draw_rectangle_lines_ex(scaled_rect, 5.0, if self.is_disabled { Color::WHITE } else { Color::BLACK });

        // Draw text with perfect centering
        let text_width = measure_text_ex(&self.text, self.font_size as u8, &font);
        let text_x = scaled_rect.x + ((scaled_rect.w - text_width) / 2.0);
        let text_y = scaled_rect.y as i32 + ((scaled_rect.h as i32 - self.font_size) / 2);

        if !use_image {
            draw_text_pro(
                &self.text,
                text_x,
                text_y as f32 + self.font_size as f32,
                self.font_size as u8,
                if self.is_disabled { WHITE } else { BLACK },
                &font
            );
        } else {
            draw_texture_ex(
                image.unwrap(),
                self.rect.x + self.rect.w / 2.0 - image.unwrap().width() as f32 * image_scale / 2.0,
                self.rect.y + self.rect.w / 2.0 - image.unwrap().height() as f32 * image_scale / 2.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(
                        image.unwrap().width() * image_scale,
                        image.unwrap().height() * image_scale
                    )),
                    source: None,
                    rotation: 0.0,
                    flip_x: false,
                    flip_y: false,
                    pivot: None
                }
            );
        }
    }

    pub fn is_hovered(&self) -> bool {
        self.rect.contains(game_mouse_position().into())
    }

    pub fn is_clicked(&self) -> bool {
        self.is_hovered() && is_mouse_button_released(MouseButton::Left)
    }
}

impl ObjectType {
    pub async fn new(
        id: u16,
        name: &str,
        texture: &str,
        obj_btn_offset: f32,
        object_types_amount: u16
    ) -> ObjectType {
        let mut x_sort = 1;
        let mut y_sort = 0;

        for _ in 0..object_types_amount {
            x_sort += 1;

            if x_sort > 16 {
                x_sort = 1;
                y_sort += 1;
            }
        }

        ObjectType {
            id,
            name: name.to_string(),
            texture: load_game_texture(texture)
                .await.expect("Failed to load name texture"),
            button: Button::new(
                move || 140.0 + (x_sort as f32 * obj_btn_offset),
                move || game_height() - (190.0 - (y_sort as f32 * obj_btn_offset)),
                || 55.0,
                || 55.0,
                name,
                10,
                false
            )
        }
    }
}

impl TextBox {
    pub fn new<Fx, Fy, Fw, Fh>(
        x: Fx,
        y: Fy,
        width: Fw,
        height: Fh,
        text: &str,
        input: &str,
        text_size: u8,
        max_length: u8,
        spaces_allowed: bool
    ) -> Self
    where
        Fx: 'static + Fn() -> f32 + Clone,
        Fy: 'static + Fn() -> f32 + Clone,
        Fw: 'static + Fn() -> f32 + Clone,
        Fh: 'static + Fn() -> f32 + Clone,
    {
        let x_clone = x.clone();
        let y_clone = y.clone();
        let w_clone = width.clone();
        let h_clone = height.clone();

        let rect_fn = Box::new(move || {
            Rect::new(x_clone(), y_clone(), w_clone(), h_clone())
        });

        TextBox {
            rect: Rect::new(x(), y(), width(), height()),
            rect_fn,
            text: text.to_string(),
            input: input.to_string(),
            text_size,
            max_length,
            spaces_allowed,
            active: false
        }
    }

    pub fn is_clicked(&self) -> bool {
        let mouse_pos = game_mouse_position();
        self.rect.contains(mouse_pos.into()) && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn is_not_clicked(&self) -> bool {
        let mouse_pos = game_mouse_position();
        !self.rect.contains(mouse_pos.into()) && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn draw(&self, font: &Font) {
        draw_rectangle(
            self.rect.x,
            self.rect.y,
            self.rect.w,
            self.rect.h,
            Color::from_rgba(
                50,
                50,
                50,
                if self.active { 100 } else { 200 }
            )
        );

        draw_text_pro(
            if !self.input.is_empty() { self.input.as_str() } else { self.text.as_str() },
            self.rect.x + 10.0,
            self.rect.y + self.rect.h / 2.0 + self.text_size as f32 / 2.0,
            self.text_size,
            if !self.input.is_empty() { WHITE } else { GRAY },
            &font
        );
    }

    pub fn input(&mut self) {
        self.rect = (self.rect_fn)();

        if self.is_clicked() {
            self.active = true;
            // Discard anything typed before this box had focus
            while get_char_pressed().is_some() {}
        }

        if self.is_not_clicked() {
            self.active = false;
        }

        if !self.active {
            return;
        }

        if is_key_pressed(KeyCode::Backspace) {
            self.input.pop();
        }

        while let Some(c) = get_char_pressed() {
            let allowed = !c.is_control() || (c == ' ' && self.spaces_allowed);

            if allowed && self.input.chars().count() < self.max_length as usize {
                self.input.push(c);
            }
        }
    }
}

impl MainLevel {
    pub fn new(
        name: &str,
        difficulty: u8,
        song: &str,
        artist: &str,
        creator: &str,
        data: String
    ) -> Self {
        return MainLevel {
            name: name.to_string(),
            difficulty,
            song: song.to_string(),
            artist: artist.to_string(),
            creator: creator.to_string(),
            completed: false,
            data: data.to_string()
        }
    }
}

impl Timer {
    pub fn new(duration: f32) -> Self {
        Self { duration, time: 0.0 }
    }

    pub fn update(&mut self) -> bool {
        self.update_with_dt(get_frame_time())
    }

    pub fn update_with_dt(&mut self, delta_time: f32) -> bool {
        self.time += delta_time;
        if self.time >= self.duration {
            self.time = 0.0;
            return true;
        }
        false
    }
}

#[macro_export]
macro_rules! impl_lua_fields {
    ($type:ty) => {
        impl mlua::UserData for Shared<$type> {
            fn add_methods<'lua, M: mlua::UserDataMethods<Self>>(methods: &mut M) {
                methods.add_method("get", |_, this, ()| Ok(this.0.get()));
                methods.add_method("set", |_, this, val: f32| {
                    this.0.set(val);
                    Ok(())
                });
            }
        }
    };
}

pub fn get_resized_rgba_bytes(path: &str, size: u32) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let img = ImageReader::open(path)?.decode()?.to_rgba8();
    let resized = image::imageops::resize(&img, size, size, image::imageops::Lanczos3);
    Ok(resized.into_raw())
}
