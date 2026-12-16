use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use crate::{ai::Hostile, core::{GameState, Player, WorldNoise}};

#[derive(Component)]
pub(super) struct PatrolRoute { origin: Vec3, phase: f32 }

pub fn spawn_patrol(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let coat = materials.add(StandardMaterial { base_color: Color::srgb(0.22, 0.27, 0.24), perceptual_roughness: 0.95, ..default() });
    let armor = materials.add(StandardMaterial { base_color: Color::srgb(0.12, 0.16, 0.16), metallic: 0.15, perceptual_roughness: 0.82, ..default() });
    for (index, position) in [Vec3::new(25.0, 1.0, -10.0), Vec3::new(-18.0, 1.0, -60.0), Vec3::new(52.0, 1.0, 16.0)].into_iter().enumerate() {
        let mut entity = commands.spawn((
            Hostile { health: 100.0, alert: 0.0, last_known_position: position },
            PatrolRoute { origin: position, phase: index as f32 * 2.1 },
            Transform::from_translation(position), GlobalTransform::default(),
            RigidBody::KinematicPositionBased,
            Collider::capsule_y(0.8, 0.32),
        ));
        entity.with_children(|parent| {
            parent.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Capsule3d::new(0.34, 0.9))), material: MeshMaterial3d(coat.clone()), transform: Transform::from_xyz(0.0, 0.73, 0.0), ..default() });
            parent.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Sphere::new(0.25))), material: MeshMaterial3d(armor.clone()), transform: Transform::from_xyz(0.0, 1.48, 0.0), ..default() });
            parent.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cuboid::new(0.12, 0.13, 0.72))), material: MeshMaterial3d(armor.clone()), transform: Transform::from_xyz(0.36, 1.12, -0.3), ..default() });
        });
    }
}

pub fn think(
    time: Res<Time>,
    mut hostiles: Query<(&mut Transform, &mut Hostile, &PatrolRoute), Without<Player>>,
    player: Query<&Transform, With<Player>>,
    mut state: ResMut<GameState>,
    noise: Res<WorldNoise>,
) {
    let player_pos = player.get_single().ok().map(|t| t.translation);
    for (mut transform, mut hostile, route) in &mut hostiles {
        if hostile.health <= 0.0 { transform.scale = Vec3::splat(0.001); continue; }
        let Some(target) = player_pos else { continue; };
        let distance = transform.translation.distance(target);
        let noise_distance = transform.translation.distance(noise.position);
        let heard_shot = noise.loudness > noise_distance * 0.9;
        if distance < 32.0 {
            hostile.alert = (hostile.alert + time.delta_secs() * 1.7).min(1.0);
            hostile.last_known_position = target;
        } else if heard_shot {
            hostile.alert = (hostile.alert + time.delta_secs() * 1.25).min(1.0);
            hostile.last_known_position = noise.position;
        } else {
            hostile.alert = (hostile.alert - time.delta_secs() * 0.2).max(0.0);
        }
        if hostile.alert > 0.45 {
            let goal = if distance < 32.0 { target } else { hostile.last_known_position };
            let to_goal = goal - transform.translation;
            if to_goal.length() > 3.0 {
                let direction = to_goal.normalize_or_zero();
                transform.translation += direction * (1.1 + hostile.alert * 1.2) * time.delta_secs();
                transform.look_at(goal, Vec3::Y);
            }
        } else {
            let t = time.elapsed_secs() * 0.22 + route.phase;
            let goal = route.origin + Vec3::new(t.sin() * 4.0, 0.0, (t * 0.7).cos() * 3.0);
            let direction = (goal - transform.translation).normalize_or_zero();
            transform.translation += direction * 0.55 * time.delta_secs();
            if direction.length_squared() > 0.01 { transform.look_at(goal, Vec3::Y); }
        }
        // Close range pressure is deliberately readable and low-frequency; cover and distance matter.
        if distance < 8.0 && hostile.alert > 0.8 {
            state.health = (state.health - 3.0 * time.delta_secs()).max(0.0);
        }
    }
}
