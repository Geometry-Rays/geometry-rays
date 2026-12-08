use std::{cell::Cell, rc::Rc};

use macroquad::prelude::{Rect, Color, Texture2D};
use mlua::IntoLuaMulti;

use crate::impl_lua_fields;

#[derive(Clone, Copy)]
pub enum GameState {
    Menu,
    LevelSelect,
    Playing,
    CreatorMenu,
    Editor,
    LevelComplete,
    LevelSettings,
    SearchPage,
    LevelPage,
    AccountPage,
    LevelUpload,
    EditorKeybinds,
    ChatMenu,
    LevelPacksMenu,
    LevelList,
}

pub struct Button {
    pub rect: Rect,
    pub rect_fn: Box<dyn Fn() -> Rect>,
    pub text: String,
    pub font_size: i32,
    pub base_color: Color,
    pub hover_scale: f32,
    pub press_offset: f32,
    pub is_pressed: bool,
    pub animation_timer: f32,
    pub is_disabled: bool,
}

pub struct TextBox {
    pub rect: Rect,
    pub rect_fn: Box<dyn Fn() -> Rect>,
    pub text: String,
    pub input: String,
    pub text_size: u8,
    pub max_length: u8,
    pub spaces_allowed: bool,
    pub active: bool
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct ObjectStruct {
    pub x: i32,
    pub y: i32,
    pub rotation: i16,
    pub no_touch: u8,
    pub hide: u8,
    pub id: u16,
    pub layer: i16,
    pub selected: bool,
    pub properties: Option<Vec<String>>
}

pub struct ObjectType {
    pub id: u16,
    pub name: String,
    pub texture: Texture2D,
    pub button: Button
}

#[derive(Clone)]
pub struct MainLevel {
    pub name: String,
    pub difficulty: u8,
    pub song: String,
    pub artist: String,
    pub creator: String,
    pub completed: bool,
    pub data: String
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelPack {
    pub id: String,
    pub name: String,
    pub difficulty: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnlineLevelSummary {
    pub id: String,
    pub name: String,
    pub creator: String,
    pub difficulty: u8,
    pub rated: bool,
}

#[derive(PartialEq)]
pub enum GameMode {
    Cube,
    Ship,
    Ball,
    Wave
}

pub struct Timer {
    pub duration: f32,
    pub time: f32,
}

#[derive(Clone, Copy)]
pub struct PlayerSnapshot {
    pub world_offset: f32,
    pub player_y: f32,
    pub cam_y: f32,
    pub rotation: f32,
    pub bg_offset: f32,
}

impl PlayerSnapshot {
    pub fn new(world_offset: f32, player_y: f32, cam_y: f32, rotation: f32, bg_offset: f32) -> Self {
        Self { world_offset, player_y, cam_y, rotation, bg_offset }
    }
}

#[derive(Clone)]
pub struct Shared<T: Copy>(pub Rc<Cell<T>>);

impl IntoLuaMulti for GameState {
    fn into_lua_multi(self, _lua: &mlua::Lua) -> mlua::Result<mlua::MultiValue> {
        unimplemented!("I'm gonna be so fr I don't know what to put here")
    }
}

impl mlua::UserData for Shared<GameState> {
    fn add_methods<'lua, M: mlua::UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("get", |_, this, ()| Ok(this.0.get().to_string()));
    }
}

impl_lua_fields!(f32);
