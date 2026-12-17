use bevy::{input::mouse::MouseMotion, prelude::*, window::{CursorGrabMode, PrimaryWindow}};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, (move_player, fade_footprints));
    }
}

#[derive(Component)]
pub struct PlayerCamera {
    yaw: f32,
    pitch: f32,
    vertical_speed: f32,
    step_distance: f32,
    step_number: u32,
}

#[derive(Component)]
struct Footprint {
    lifetime: Timer,
}

#[derive(Resource)]
pub struct FootprintAssets {
    pub mesh: Handle<Mesh>,
    pub material: Handle<StandardMaterial>,
}

pub fn island_height(x: f32, z: f32) -> f32 {
    let radial = ((x / 152.0).powi(2) + (z / 116.0).powi(2)).sqrt();
    if radial > 1.03 {
        return -((radial - 1.03) * 34.0).clamp(0.0, 38.0);
    }

    let beach = ((1.03 - radial) / 0.32).clamp(0.0, 1.0);
    let interior = ((0.83 - radial) / 0.27).clamp(0.0, 1.0);
    let beach_height = beach * 4.1;
    let hill_mask = smooth01(interior);
    let hill_1 = 5.4 * (-((x + 38.0).powi(2) / 920.0 + (z + 4.0).powi(2) / 680.0)).exp();
    let hill_2 = 4.0 * (-((x - 48.0).powi(2) / 720.0 + (z - 12.0).powi(2) / 1050.0)).exp();
    let ridge = 2.5 * (-((x + 2.0).powi(2) / 2100.0 + (z + 46.0).powi(2) / 420.0)).exp();
    let broad_noise = (x * 0.035).sin() * (z * 0.027).cos() * 0.68
        + (x * 0.081 + z * 0.043).sin() * 0.21;
    beach_height + hill_mask * (3.4 + hill_1 + hill_2 + ridge + broad_noise)
}

fn smooth01(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn spawn_player(
    mut commands: Commands,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::Locked;
        window.cursor_options.visible = false;
    }

    let x = 0.0;
    let z = 99.0;
    let yaw = 0.0;
    let pitch = -0.025;
    let position = Vec3::new(x, island_height(x, z) + 1.72, z);
    commands.spawn((
        Camera3dBundle {
            camera: Camera {
                hdr: false,
                ..default()
            },
            projection: PerspectiveProjection {
                fov: 76.0_f32.to_radians(),
                near: 0.08,
                far: 1_200.0,
                ..default()
            }
            .into(),
            transform: Transform::from_translation(position)
                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch)),
            ..default()
        },
        PlayerCamera {
            yaw,
            pitch,
            vertical_speed: 0.0,
            step_distance: 0.0,
            step_number: 0,
        },
    ));
}

fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse: EventReader<MouseMotion>,
    mut player: Query<(&mut Transform, &mut PlayerCamera)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    assets: Res<FootprintAssets>,
    audio: Res<AssetServer>,
    mut commands: Commands,
) {
    let Ok((mut transform, mut camera)) = player.get_single_mut() else { return; };
    let locked = windows.get_single()
        .map(|window| window.cursor_options.grab_mode == CursorGrabMode::Locked)
        .unwrap_or(false);

    if locked {
        let motion = mouse.read().fold(Vec2::ZERO, |total, event| total + event.delta);
        camera.yaw -= motion.x * 0.0024;
        camera.pitch = (camera.pitch - motion.y * 0.0024).clamp(-1.25, 1.1);
    } else {
        let _ = mouse.read().count();
    }

    transform.rotation = Quat::from_rotation_y(camera.yaw) * Quat::from_rotation_x(camera.pitch);

    let mut input = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { input.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) { input.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) { input.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { input.x += 1.0; }
    let moving = input.length_squared() > 0.0 && locked;
    let mut horizontal_delta = Vec3::ZERO;

    if moving {
        input = input.normalize();
        let speed = if keys.pressed(KeyCode::ShiftLeft) { 11.0 } else { 6.2 };
        let rotated = Quat::from_rotation_y(camera.yaw) * input;
        horizontal_delta = Vec3::new(rotated.x, 0.0, rotated.z) * speed * time.delta_secs().min(0.05);
    }

    let proposed_x = transform.translation.x + horizontal_delta.x;
    let proposed_z = transform.translation.z + horizontal_delta.z;
    let proposed_ground = island_height(proposed_x, proposed_z);
    let current_ground = island_height(transform.translation.x, transform.translation.z);
    if proposed_ground > 0.45 && proposed_ground < current_ground + 1.2 {
        transform.translation.x = proposed_x;
        transform.translation.z = proposed_z;
    }

    let ground_y = island_height(transform.translation.x, transform.translation.z) + 1.72;
    if keys.just_pressed(KeyCode::Space) && transform.translation.y <= ground_y + 0.06 {
        camera.vertical_speed = 5.7;
    }
    camera.vertical_speed -= 17.0 * time.delta_secs().min(0.05);
    transform.translation.y += camera.vertical_speed * time.delta_secs().min(0.05);
    if transform.translation.y < ground_y {
        transform.translation.y = ground_y;
        camera.vertical_speed = 0.0;
    }

    if moving {
        camera.step_distance += horizontal_delta.length();
        if camera.step_distance > 0.82 {
            camera.step_distance = 0.0;
            let side = if camera.step_number % 2 == 0 { -0.17 } else { 0.17 };
            camera.step_number = camera.step_number.wrapping_add(1);
            let right = Quat::from_rotation_y(camera.yaw) * Vec3::X;
            let print_position = transform.translation + right * side - Vec3::Y * 1.69;
            commands.spawn((
                PbrBundle {
                    mesh: Mesh3d(assets.mesh.clone()),
                    material: MeshMaterial3d(assets.material.clone()),
                    transform: Transform::from_translation(print_position)
                        .with_rotation(Quat::from_rotation_y(camera.yaw))
                        .with_scale(Vec3::new(0.15, 0.018, 0.28)),
                    ..default()
                },
                Footprint { lifetime: Timer::from_seconds(55.0, TimerMode::Once) },
            ));
            commands.spawn((
                AudioPlayer::new(audio.load("audio/footstep.wav")),
                PlaybackSettings::DESPAWN,
            ));
        }
    } else {
        camera.step_distance = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::island_height;

    #[test]
    fn procedural_island_has_a_walkable_center_and_submerged_shelf() {
        assert!(island_height(0.0, 0.0) > 7.0);
        assert!(island_height(0.0, 99.0) > 0.0);
        assert!(island_height(260.0, 0.0) < 0.0);
    }
}

fn fade_footprints(
    time: Res<Time>,
    mut commands: Commands,
    mut prints: Query<(Entity, &mut Footprint, &mut Transform)>,
) {
    for (entity, mut print, mut transform) in &mut prints {
        print.lifetime.tick(time.delta());
        let progress = print.lifetime.fraction();
        transform.scale.y = 0.018 * (1.0 - progress).max(0.0);
        if print.lifetime.is_finished() {
            commands.entity(entity).despawn_recursive();
        }
    }
}
