use bevy::prelude::*;
use crate::{core::{GameState, MainCamera, WorldNoise}, ai::Hostile};

#[derive(Component)]
pub struct Rifle;

#[derive(Component)]
pub(super) struct Tracer { life: Timer }

pub fn spawn_rifle(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, camera: Query<Entity, With<MainCamera>>, existing_rifles: Query<Entity, With<Rifle>>) {
    if !existing_rifles.is_empty() { return; }
    let Ok(camera) = camera.get_single() else { return; };
    let metal = materials.add(StandardMaterial { base_color: Color::srgb(0.10, 0.13, 0.14), metallic: 0.68, perceptual_roughness: 0.34, ..default() });
    let polymer = materials.add(StandardMaterial { base_color: Color::srgb(0.17, 0.19, 0.17), perceptual_roughness: 0.88, ..default() });
    commands.entity(camera).with_children(|parent| {
        parent.spawn((PbrBundle { mesh: Mesh3d(meshes.add(Cuboid::new(0.16, 0.17, 0.62))), material: MeshMaterial3d(metal.clone()), transform: Transform::from_xyz(0.27, -0.25, -0.55), ..default() }, Rifle));
        parent.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cuboid::new(0.09, 0.12, 0.31))), material: MeshMaterial3d(polymer.clone()), transform: Transform::from_xyz(0.27, -0.36, -0.38), ..default() });
        parent.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cylinder::new(0.035, 0.44))), material: MeshMaterial3d(metal), transform: Transform::from_xyz(0.27, -0.235, -0.95).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), ..default() });
    });
}

pub fn fire(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<GameState>,
    mut noise: ResMut<WorldNoise>,
    camera: Query<&GlobalTransform, With<MainCamera>>,
    mut hostiles: Query<(Entity, &GlobalTransform, &mut Hostile)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !buttons.just_pressed(MouseButton::Left) || state.ammo == 0 || state.health <= 0.0 { return; }
    let Ok(camera) = camera.get_single() else { return; };
    let origin = camera.translation();
    let direction = camera.forward();
    state.ammo -= 1;
    noise.position = origin;
    noise.loudness = 105.0;

    // Deterministic hitscan against the nearest target close to the aim ray; suitable for a local field build.
    let mut hit: Option<(Entity, f32)> = None;
    for (entity, transform, hostile) in &mut hostiles {
        if hostile.health <= 0.0 { continue; }
        let offset = transform.translation() + Vec3::Y * 0.9 - origin;
        let along = offset.dot(*direction);
        let miss = (offset - *direction * along).length();
        if (0.0..=110.0).contains(&along) && miss < 0.78 + along * 0.006 && hit.map(|(_, d)| along < d).unwrap_or(true) {
            hit = Some((entity, along));
        }
    }
    if let Some((entity, _)) = hit {
        if let Ok((_, _, mut target)) = hostiles.get_mut(entity) { target.health -= 34.0; }
    }
    let endpoint = origin + *direction * 1.45;
    let tracer_material = materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.53, 0.18), emissive: Color::srgb(2.4, 0.8, 0.2).into(), ..default() });
    commands.spawn((PbrBundle {
        mesh: Mesh3d(meshes.add(Cuboid::new(0.035, 0.035, 0.65))), material: MeshMaterial3d(tracer_material),
        transform: Transform::from_translation(endpoint).looking_at(endpoint + *direction, Vec3::Y), ..default()
    }, Tracer { life: Timer::from_seconds(0.055, TimerMode::Once) }));
}

pub fn reload(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<GameState>) {
    if state.health > 0.0 && keys.just_pressed(KeyCode::KeyR) {
        let (ammo, reserve) = reload_magazine(state.ammo, state.reserve_ammo, 30);
        state.ammo = ammo;
        state.reserve_ammo = reserve;
    }
}

fn reload_magazine(ammo: u32, reserve: u32, capacity: u32) -> (u32, u32) {
    let loaded = capacity.saturating_sub(ammo).min(reserve);
    (ammo + loaded, reserve - loaded)
}

#[cfg(test)]
mod tests {
    use super::reload_magazine;

    #[test]
    fn reload_fills_magazine_and_preserves_unspent_reserve() {
        assert_eq!(reload_magazine(8, 90, 30), (30, 68));
    }

    #[test]
    fn reload_uses_only_remaining_rounds_when_reserve_is_low() {
        assert_eq!(reload_magazine(4, 7, 30), (11, 0));
    }

    #[test]
    fn reload_does_not_overfill_or_consume_ammo_when_already_full() {
        assert_eq!(reload_magazine(30, 7, 30), (30, 7));
    }
}

pub fn animate_tracers(time: Res<Time>, mut commands: Commands, mut query: Query<(Entity, &mut Tracer)>) {
    for (entity, mut tracer) in &mut query {
        tracer.life.tick(time.delta());
        if tracer.life.finished() { commands.entity(entity).despawn_recursive(); }
    }
}
