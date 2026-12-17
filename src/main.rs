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
    #[cfg(target_os = "windows")]
    install_panic_reporter();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.68, 0.78, 0.86)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "WHITEOUT PROTOCOL | Полевой билд".into(),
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

#[cfg(target_os = "windows")]
fn install_panic_reporter() {
    use std::{fs, panic, path::PathBuf};

    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let details = format!(
            "WHITEOUT PROTOCOL encountered a fatal error.\n\n{panic_info}\n\n"
        );
        let mut log_path = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        log_path.push("WHITEOUTPROTOCOL");
        let _ = fs::create_dir_all(&log_path);
        log_path.push("crash.log");
        let saved = fs::write(&log_path, &details).is_ok();

        let message = if saved {
            format!("{details}Crash report saved to:\n{}", log_path.display())
        } else {
            details
        };
        show_fatal_error_dialog(&message);
        previous_hook(panic_info);
    }));
}

#[cfg(target_os = "windows")]
fn show_fatal_error_dialog(message: &str) {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            window: *mut c_void,
            text: *const u16,
            caption: *const u16,
            kind: u32,
        ) -> i32;
    }

    let message: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let caption: Vec<u16> = "WHITEOUT PROTOCOL — startup/runtime error"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    const MB_OK: u32 = 0x0000;
    const MB_ICONERROR: u32 = 0x0010;

    // This is a standard Windows modal error dialog and does not require a console window.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            caption.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
