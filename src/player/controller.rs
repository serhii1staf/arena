use bevy::{input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, PrimaryWindow}};
use bevy_rapier3d::prelude::*;

use crate::core::{GameState, MainCamera, Player};

const START_YAW: f32 = 0.85;
const START_PITCH: f32 = -0.06;

#[derive(Component, Default)]
pub struct LookAngles { pub yaw: f32, pub pitch: f32 }

#[derive(Component, Default)]
pub struct MotionState { pub vertical_speed: f32, pub grounded: bool, pub crouched: bool, pub sprinting: bool }

pub fn spawn_player(mut commands: Commands, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
        window.cursor_options.visible = false;
    }
    commands.spawn((
        Player,
        LookAngles { yaw: START_YAW, pitch: START_PITCH },
        MotionState::default(),
        RigidBody::KinematicPositionBased,
        Collider::capsule_y(0.74, 0.32),
        KinematicCharacterController { offset: CharacterLength::Absolute(0.02), ..default() },
        Transform::from_xyz(8.0, 1.12, 36.0).with_rotation(Quat::from_rotation_y(START_YAW)),
        GlobalTransform::default(),
    )).with_children(|parent| {
        parent.spawn((Camera3dBundle {
            // This prototype uses SDR colors and does not need an HDR render target.
            camera: Camera { hdr: false, ..default() },
            projection: PerspectiveProjection { fov: 78.0_f32.to_radians(), near: 0.05, far: 650.0, ..default() }.into(),
            transform: Transform::from_xyz(0.0, 0.52, 0.0)
                .with_rotation(Quat::from_rotation_x(START_PITCH)),
            ..default()
        }, MainCamera));
    });
}

pub fn look(
    mut motion: EventReader<MouseMotion>,
    mut player: Query<(&mut Transform, &mut LookAngles), With<Player>>,
    mut cameras: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
    state: Res<GameState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        if let Ok(mut window) = windows.get_single_mut() {
            let locked = window.cursor_options.grab_mode == CursorGrabMode::Locked;
            window.cursor_options.grab_mode = if locked { CursorGrabMode::None } else { CursorGrabMode::Locked };
            window.cursor_options.visible = locked;
        }
    }
    let Ok((mut transform, mut angles)) = player.get_single_mut() else { return; };
    if windows.get_single().map(|w| w.cursor_options.grab_mode != CursorGrabMode::Locked).unwrap_or(true) { return; }
    let delta = motion.read().fold(Vec2::ZERO, |sum, event| sum + event.delta);
    angles.yaw -= delta.x * state.sensitivity;
    angles.pitch = (angles.pitch - delta.y * state.sensitivity).clamp(-1.48, 1.48);
    transform.rotation = Quat::from_rotation_y(angles.yaw);
    if let Ok(mut camera) = cameras.get_single_mut() {
        camera.rotation = Quat::from_rotation_x(angles.pitch);
    }
}

pub fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&Transform, &mut KinematicCharacterController, &mut MotionState), With<Player>>,
    mut state: ResMut<GameState>,
) {
    let Ok((transform, mut controller, mut motion)) = query.get_single_mut() else { return; };
    if state.health <= 0.0 {
        motion.sprinting = false;
        controller.translation = Some(Vec3::ZERO);
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let mut input = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { input.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) { input.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) { input.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { input.x += 1.0; }
    let moving = input.length_squared() > 0.0;
    if moving { input = input.normalize(); }
    let sprinting = keys.pressed(KeyCode::ShiftLeft) && moving && state.stamina > 0.0;
    motion.sprinting = sprinting;
    motion.crouched = keys.pressed(KeyCode::ControlLeft);
    let speed = if motion.crouched { 2.1 } else if sprinting { 7.0 } else { 4.1 };
    if transform.translation.y <= 1.14 {
        motion.grounded = true;
        motion.vertical_speed = motion.vertical_speed.max(0.0);
    } else {
        motion.grounded = false;
    }
    let horizontal = transform.rotation * input * speed * dt;
    if sprinting { state.stamina = (state.stamina - 22.0 * dt).max(0.0); }
    if keys.just_pressed(KeyCode::Space) && motion.grounded { motion.vertical_speed = 5.2; motion.grounded = false; }
    motion.vertical_speed -= 17.0 * dt;
    let mut translation = horizontal;
    translation.y += motion.vertical_speed * dt;
    controller.translation = Some(translation);
}

pub fn recover_stamina(
    time: Res<Time>,
    mut state: ResMut<GameState>,
    player: Query<&MotionState, With<Player>>,
) {
    let sprinting = player.get_single().map(|motion| motion.sprinting).unwrap_or(false);
    if !sprinting {
        state.stamina = (state.stamina + 13.0 * time.delta_secs()).min(100.0);
    }
}

pub fn respawn(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<GameState>,
    mut player: Query<(&mut Transform, &mut LookAngles, &mut MotionState), With<Player>>,
    mut camera: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
) {
    if state.health > 0.0 || !keys.just_pressed(KeyCode::Enter) { return; }
    state.health = 100.0;
    state.stamina = 100.0;
    state.ammo = 30;
    state.reserve_ammo = state.reserve_ammo.max(60);
    if let Ok((mut transform, mut angles, mut motion)) = player.get_single_mut() {
        transform.translation = Vec3::new(8.0, 1.12, 36.0);
        transform.rotation = Quat::IDENTITY;
        angles.yaw = 0.0;
        angles.pitch = 0.0;
        motion.vertical_speed = 0.0;
        motion.grounded = true;
        motion.sprinting = false;
    }
    if let Ok(mut transform) = camera.get_single_mut() {
        transform.rotation = Quat::IDENTITY;
    }
}

pub fn use_medkit(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<GameState>) {
    if !keys.just_pressed(KeyCode::KeyQ) || state.health <= 0.0 { return; }
    let (health, medkits) = consume_medkit(state.health, state.medkits);
    state.health = health;
    state.medkits = medkits;
}

fn consume_medkit(health: f32, medkits: u8) -> (f32, u8) {
    if medkits == 0 || health <= 0.0 || health >= 100.0 { return (health, medkits); }
    ((health + 45.0).min(100.0), medkits - 1)
}

#[cfg(test)]
mod tests {
    use super::consume_medkit;

    #[test]
    fn medkit_restores_health_and_is_consumed() {
        assert_eq!(consume_medkit(60.0, 2), (100.0, 1));
        assert_eq!(consume_medkit(30.0, 1), (75.0, 0));
    }

    #[test]
    fn medkit_is_not_consumed_when_unavailable_or_unneeded() {
        assert_eq!(consume_medkit(30.0, 0), (30.0, 0));
        assert_eq!(consume_medkit(100.0, 1), (100.0, 1));
        assert_eq!(consume_medkit(0.0, 1), (0.0, 1));
    }
}
