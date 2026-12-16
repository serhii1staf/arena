#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ai;
mod core;
mod player;
mod ui;
mod weapons;
mod world;

use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*};
use bevy_rapier3d::prelude::*;
use core::{GamePlugin, GameState};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.68, 0.78, 0.86)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "WHITEOUT PROTOCOL | Field build".into(),
                resolution: (1440.0, 900.0).into(),
                resizable: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((RapierPhysicsPlugin::<NoUserData>::default(), FrameTimeDiagnosticsPlugin))
        .insert_resource(GameState::default())
        .add_plugins(GamePlugin)
        .run();
}
