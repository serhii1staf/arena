#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod ambience;
mod island;
mod player;

use bevy::{prelude::*, window::{CursorGrabMode, MonitorSelection, PrimaryWindow, WindowMode}};

fn main() {
    #[cfg(target_os = "windows")]
    install_panic_reporter();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.53, 0.78, 0.91)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "WHITEOUT PROTOCOL".into(),
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                resizable: true,
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((island::IslandPlugin, player::PlayerPlugin, ambience::AmbiencePlugin))
        .add_systems(Update, window_shortcuts)
        .run();
}

fn window_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = windows.get_single_mut() else { return; };

    if keys.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }

    if keys.just_pressed(KeyCode::Escape) {
        let locked = window.cursor_options.grab_mode == CursorGrabMode::Locked;
        window.cursor_options.grab_mode = if locked { CursorGrabMode::None } else { CursorGrabMode::Locked };
        window.cursor_options.visible = locked;
    }
}

#[cfg(target_os = "windows")]
fn install_panic_reporter() {
    use std::{fs, panic, path::PathBuf};

    let previous_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        let details = format!("WHITEOUT PROTOCOL encountered a fatal error.\n\n{panic_info}\n\n");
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
        fn MessageBoxW(window: *mut c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }

    let message: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let caption: Vec<u16> = "WHITEOUT PROTOCOL — fatal error".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), message.as_ptr(), caption.as_ptr(), 0x10);
    }
}
