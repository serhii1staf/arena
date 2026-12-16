use bevy::prelude::*;
use crate::{core::{GameState, MainCamera}, ai::Hostile};

#[derive(Component)]
pub struct Rifle;

#[derive(Component)]
struct Tracer { life: Timer }

pub fn spawn_rifle(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, camera: Query<Entity, With<MainCamera>>, existing_rifles: Query<Entity, With<Rifle>>) {
    if !existing_rifles.is_empty() { return; }
    let Ok(camera) = camera.get_single() else { return; };
    let metal = materials.add(StandardMaterial { base_color: Color::srgb(0.10, 0.13, 0.14), metallic: 0.68, perceptual_roughness: 0.34, ..default() });
    let polymer = materials.add(StandardMaterial { base_color: Color::srgb(0.17, 0.19, 0.17), perceptual_roughness: 0.88, ..default() });
    commands.entity(camera).with_children(|parent| {
        parent.spawn((PbrBundle { mesh: meshes.add(Cuboid::new(0.16, 0.17, 0.62)), material: metal.clone(), transform: Transform::from_xyz(0.27, -0.25, -0.55), ..default() }, Rifle));
        parent.spawn(PbrBundle { mesh: meshes.add(Cuboid::new(0.09, 0.12, 0.31)), material: polymer.clone(), transform: Transform::from_xyz(0.27, -0.36, -0.38), ..default() });
        parent.spawn(PbrBundle { mesh: meshes.add(Cylinder::new(0.035, 0.44)), material: metal, transform: Transform::from_xyz(0.27, -0.235, -0.95).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)), ..default() });
    });
}

pub fn fire(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<GameState>,
    camera: Query<&GlobalTransform, With<MainCamera>>,
    mut hostiles: Query<(Entity, &GlobalTransform, &mut Hostile)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !buttons.just_pressed(MouseButton::Left) || state.ammo == 0 { return; }
    let Ok(camera) = camera.get_single() else { return; };
    let origin = camera.translation();
    let direction = camera.forward();
    state.ammo -= 1;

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
        mesh: meshes.add(Cuboid::new(0.035, 0.035, 0.65)), material: tracer_material,
        transform: Transform::from_translation(endpoint).looking_at(endpoint + *direction, Vec3::Y), ..default()
    }, Tracer { life: Timer::from_seconds(0.055, TimerMode::Once) }));
}

pub fn reload(keys: Res<ButtonInput<KeyCode>>, mut state: ResMut<GameState>) {
    if keys.just_pressed(KeyCode::KeyR) && state.ammo < 30 && state.reserve_ammo > 0 {
        let need = 30 - state.ammo;
        let loaded = need.min(state.reserve_ammo);
        state.ammo += loaded;
        state.reserve_ammo -= loaded;
    }
}

pub fn animate_tracers(time: Res<Time>, mut commands: Commands, mut query: Query<(Entity, &mut Tracer)>) {
    for (entity, mut tracer) in &mut query {
        tracer.life.tick(time.delta());
        if tracer.life.finished() { commands.entity(entity).despawn_recursive(); }
    }
}
