use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

use crate::core::{FieldSupply, GameState, Objective, Player, SupplyKind, WorldNoise};

#[derive(Component)]
pub(super) struct SnowFlake { drift: Vec3 }

pub fn build_site(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let snow = materials.add(StandardMaterial { base_color: Color::srgb(0.78, 0.84, 0.87), perceptual_roughness: 0.94, ..default() });
    let packed_snow = materials.add(StandardMaterial { base_color: Color::srgb(0.46, 0.56, 0.61), perceptual_roughness: 0.78, ..default() });
    let concrete = materials.add(StandardMaterial { base_color: Color::srgb(0.31, 0.36, 0.37), perceptual_roughness: 0.9, ..default() });
    let rust = materials.add(StandardMaterial { base_color: Color::srgb(0.28, 0.20, 0.15), metallic: 0.62, perceptual_roughness: 0.72, ..default() });
    let pine = materials.add(StandardMaterial { base_color: Color::srgb(0.10, 0.19, 0.16), perceptual_roughness: 0.92, ..default() });
    let dark = materials.add(StandardMaterial { base_color: Color::srgb(0.09, 0.12, 0.13), perceptual_roughness: 0.6, ..default() });
    let weathered_wood = materials.add(StandardMaterial { base_color: Color::srgb(0.27, 0.23, 0.18), perceptual_roughness: 0.96, ..default() });
    let warm_light = materials.add(StandardMaterial { base_color: Color::srgb(0.75, 0.53, 0.26), emissive: Color::srgb(1.1, 0.54, 0.13).into(), ..default() });

    // A broad, traversable field; structures are spaced as tactical landmarks rather than a flat arena.
    spawn_box(&mut commands, &mut meshes, snow.clone(), Vec3::new(0.0, -0.4, 0.0), Vec3::new(260.0, 0.8, 260.0), true);
    spawn_box(&mut commands, &mut meshes, packed_snow.clone(), Vec3::new(8.0, 0.02, 18.0), Vec3::new(9.0, 0.08, 100.0), false);
    spawn_box(&mut commands, &mut meshes, packed_snow.clone(), Vec3::new(8.0, 0.03, -18.0), Vec3::new(9.0, 0.1, 100.0), false);

    // Industrial plant: broken roofline, pipework, loading bay and exposed steel framing.
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(0.0, 3.0, -48.0), Vec3::new(34.0, 6.0, 2.0), true);
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(-16.0, 3.0, -37.0), Vec3::new(2.0, 6.0, 24.0), true);
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(16.0, 3.0, -37.0), Vec3::new(2.0, 6.0, 24.0), true);
    spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(-9.0, 5.8, -39.0), Vec3::new(13.0, 0.5, 18.0), true);
    spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(12.0, 4.5, -44.0), Vec3::new(0.5, 9.0, 0.5), true);
    spawn_box(&mut commands, &mut meshes, dark.clone(), Vec3::new(-1.0, 1.0, -47.0), Vec3::new(2.2, 2.0, 0.2), false);
    // Interior machinery: control benches, tanks, cable trays and a service pit.
    for (x, z, h) in [(-11.0, -41.0, 1.4), (-5.0, -44.0, 2.0), (7.0, -40.0, 1.1), (11.0, -34.0, 1.8)] {
        spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(x, h * 0.5, z), Vec3::new(2.0, h, 2.0), true);
    }
    for x in [-12.0, -4.0, 4.0, 12.0] {
        spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(x, 3.5, -32.0), Vec3::new(0.22, 0.22, 26.0), false);
    }

    // Forward checkpoint and a separate military compound to the east.
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(7.0, 2.2, 20.0), Vec3::new(16.0, 4.4, 1.2), true);
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(0.0, 2.2, 13.0), Vec3::new(1.2, 4.4, 14.0), true);
    spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(5.0, 5.3, 20.0), Vec3::new(0.4, 2.2, 0.4), true);
    spawn_box(&mut commands, &mut meshes, concrete.clone(), Vec3::new(37.0, 2.0, 4.0), Vec3::new(21.0, 4.0, 18.0), true);
    spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(37.0, 4.1, 4.0), Vec3::new(21.5, 0.3, 18.5), true);
    for (x, z) in [(30.0, -1.0), (44.0, -1.0), (30.0, 9.0), (44.0, 9.0)] {
        spawn_box(&mut commands, &mut meshes, dark.clone(), Vec3::new(x, 0.8, z), Vec3::new(2.0, 1.6, 1.8), true);
    }

    // Frozen reservoir, broken rail spur and a small watch platform.
    let ice = materials.add(StandardMaterial { base_color: Color::srgb(0.31, 0.48, 0.55), metallic: 0.08, perceptual_roughness: 0.22, ..default() });
    spawn_box(&mut commands, &mut meshes, ice, Vec3::new(-52.0, -0.03, 24.0), Vec3::new(48.0, 0.12, 34.0), false);
    for z in [-4.0, -1.0] { spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(-42.0, 0.12, z), Vec3::new(64.0, 0.2, 0.22), false); }
    for i in 0..22 { spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(-73.0 + i as f32 * 3.0, 0.02, -2.5), Vec3::new(0.38, 0.12, 6.0), false); }
    for x in [-28.0, -24.0, -20.0, -16.0] { spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(x, 4.0, 37.0), Vec3::new(0.28, 8.0, 0.28), true); }
    spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(-22.0, 8.0, 37.0), Vec3::new(13.0, 0.3, 13.0), true);
    // A weather station cabin gives this sector a small, readable interior in contrast to the plant.
    spawn_ruined_cabin(&mut commands, &mut meshes, &weathered_wood, &rust, &dark, Vec3::new(-58.0, 0.0, -28.0));
    // Ladder silhouette and guard rails add readable vertical structure at the observation platform.
    for x in [-25.5, -18.5] {
        spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(x, 3.8, 34.3), Vec3::new(0.2, 7.6, 0.2), true);
    }
    for step in 0..15 {
        spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(-22.0, 0.45 + step as f32 * 0.48, 34.3), Vec3::new(6.8, 0.12, 0.18), true);
    }
    for x in [-28.2, -15.8] {
        spawn_box(&mut commands, &mut meshes, rust.clone(), Vec3::new(x, 9.0, 37.0), Vec3::new(0.18, 2.0, 0.18), true);
    }

    // Tree line built from varied trunk and tiered evergreen canopies. Deterministic layout avoids asset needs.
    for i in 0..72 {
        let a = i as f32 * 2.399;
        let radius = 54.0 + (i % 7) as f32 * 5.5;
        let x = a.cos() * radius;
        let z = a.sin() * radius;
        if (x.abs() < 24.0 && z < -24.0 && z > -64.0) || (x > 24.0 && x < 52.0 && z.abs() < 15.0) { continue; }
        spawn_tree(&mut commands, &mut meshes, &mut materials, Vec3::new(x, 0.0, z), i, &pine, &rust, &snow);
    }

    // Mission markers have distinct silhouette/light and are actual interactable entities.
    spawn_objective(&mut commands, &mut meshes, &mut materials, Vec3::new(-6.0, 0.0, -37.0), "НАЙТИ ПОЛЕВОЙ ЖУРНАЛ", &warm_light);
    spawn_objective(&mut commands, &mut meshes, &mut materials, Vec3::new(37.0, 0.0, 4.0), "ЗАХВАТИТЬ РЕТРАНСЛЯТОР", &warm_light);
    spawn_objective(&mut commands, &mut meshes, &mut materials, Vec3::new(-52.0, 0.0, 24.0), "ИССЛЕДОВАТЬ ЛЁД", &warm_light);
    let supply_green = materials.add(StandardMaterial { base_color: Color::srgb(0.22, 0.31, 0.24), metallic: 0.18, perceptual_roughness: 0.82, ..default() });
    let supply_red = materials.add(StandardMaterial { base_color: Color::srgb(0.49, 0.20, 0.14), metallic: 0.12, perceptual_roughness: 0.82, ..default() });
    spawn_supply(&mut commands, &mut meshes, Vec3::new(10.0, 0.0, 32.0), SupplyKind::Medical, &supply_red);
    spawn_supply(&mut commands, &mut meshes, Vec3::new(37.0, 0.0, 13.0), SupplyKind::Ammunition, &supply_green);
    spawn_supply(&mut commands, &mut meshes, Vec3::new(-7.0, 0.0, -35.0), SupplyKind::Ammunition, &supply_green);

    // Lightweight local snowfall: shared mesh/material and deterministic wraparound keep the cost bounded.
    let flake_mesh = meshes.add(Sphere::new(0.025));
    let flake_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.96, 1.0),
        emissive: Color::srgb(0.22, 0.27, 0.3).into(),
        ..default()
    });
    for i in 0..180 {
        let seed = i as f32;
        let x = (seed * 12.9898).sin() * 30.0;
        let z = (seed * 4.1414).cos() * 30.0;
        let y = 3.0 + (seed * 0.73).sin().abs() * 17.0;
        commands.spawn((
            PbrBundle {
                mesh: Mesh3d(flake_mesh.clone()),
                material: MeshMaterial3d(flake_material.clone()),
                transform: Transform::from_xyz(8.0 + x, y, 36.0 + z),
                ..default()
            },
            SnowFlake { drift: Vec3::new(0.5 + (seed * 0.31).sin(), -2.2 - (seed * 0.17).cos().abs(), 0.25) },
        ));
    }

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight { illuminance: 8500.0, shadows_enabled: true, ..default() },
        transform: Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.72, -0.55, 0.0)),
        ..default()
    });
    commands.spawn(PointLightBundle {
        point_light: PointLight { intensity: 900.0, range: 16.0, color: Color::srgb(1.0, 0.64, 0.32), shadows_enabled: true, ..default() },
        transform: Transform::from_xyz(-4.0, 3.2, -36.0), ..default()
    });
    commands.insert_resource(AmbientLight { color: Color::srgb(0.64, 0.76, 0.9), brightness: 180.0, ..default() });
}

fn spawn_box(commands: &mut Commands, meshes: &mut Assets<Mesh>, material: Handle<StandardMaterial>, pos: Vec3, size: Vec3, solid: bool) {
    let mut entity = commands.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))), material: MeshMaterial3d(material), transform: Transform::from_translation(pos), ..default() });
    if solid { entity.insert((RigidBody::Fixed, Collider::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5))); }
}

fn spawn_tree(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, p: Vec3, i: usize, pine: &Handle<StandardMaterial>, bark: &Handle<StandardMaterial>, snow: &Handle<StandardMaterial>) {
    let height = 8.0 + (i % 5) as f32 * 1.45;
    commands.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cylinder::new(0.3, height * 0.52))), material: MeshMaterial3d(bark.clone()), transform: Transform::from_translation(p + Vec3::Y * height * 0.26), ..default() }).insert((RigidBody::Fixed, Collider::cylinder(height * 0.26, 0.28)));
    for tier in 0..3 {
        let h = height * (0.43 - tier as f32 * 0.075);
        let r = height * (0.27 - tier as f32 * 0.045);
        commands.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cone::new(r, h))), material: MeshMaterial3d(pine.clone()), transform: Transform::from_translation(p + Vec3::Y * (height * (0.43 + tier as f32 * 0.18))), ..default() });
        if tier == 0 && i % 3 == 0 {
            commands.spawn(PbrBundle { mesh: Mesh3d(meshes.add(Cone::new(r * 0.72, h * 0.84))), material: MeshMaterial3d(snow.clone()), transform: Transform::from_translation(p + Vec3::Y * (height * 0.49)), ..default() });
        }
    }
}

fn spawn_objective(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, p: Vec3, label: &'static str, glow: &Handle<StandardMaterial>) {
    commands.spawn((PbrBundle { mesh: Mesh3d(meshes.add(Cuboid::new(0.75, 1.0, 0.75))), material: MeshMaterial3d(glow.clone()), transform: Transform::from_translation(p + Vec3::Y * 0.55), ..default() }, Objective { label, collected: false }));
    commands.spawn(PointLightBundle { point_light: PointLight { intensity: 220.0, range: 5.0, color: Color::srgb(1.0, 0.48, 0.14), ..default() }, transform: Transform::from_translation(p + Vec3::Y * 1.7), ..default() });
}

pub fn objective_interaction(
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    mut objectives: Query<(&mut Transform, &mut Objective), (With<Objective>, Without<Player>)>,
    mut supplies: Query<
        (&mut Transform, &mut FieldSupply),
        (With<FieldSupply>, Without<Objective>, Without<Player>),
    >,
    mut state: ResMut<GameState>,
) {
    if !keys.just_pressed(KeyCode::KeyE) { return; }
    let Ok(player) = player.get_single() else { return; };
    for (mut transform, mut objective) in &mut objectives {
        if !objective.collected && player.translation.distance(transform.translation) < 3.2 {
            objective.collected = true;
            transform.scale = Vec3::splat(0.001);
            state.objectives = state.objectives.saturating_add(1);
            info!("Recovered mission evidence: {}", objective.label);
            return;
        }
    }
    for (mut transform, mut supply) in &mut supplies {
        if supply.collected || player.translation.distance(transform.translation) >= 3.2 { continue; }
        supply.collected = true;
        transform.scale = Vec3::splat(0.001);
        match supply.kind {
            SupplyKind::Ammunition => state.reserve_ammo = state.reserve_ammo.saturating_add(60),
            SupplyKind::Medical => state.medkits = state.medkits.saturating_add(1),
        }
        info!("Recovered field supply: {:?}", supply.kind);
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objective_interaction_queries_pass_bevy_access_validation() {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(GameState::default());
        world.spawn((Player, Transform::default()));
        world.spawn((
            Objective {
                label: "test evidence",
                collected: false,
            },
            Transform::default(),
        ));
        world.spawn((
            FieldSupply {
                kind: SupplyKind::Ammunition,
                collected: false,
            },
            Transform::default(),
        ));

        let mut schedule = Schedule::default();
        schedule.add_systems(objective_interaction);
        schedule.run(&mut world);
    }
}

pub fn update_snowfall(
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    mut flakes: Query<(&mut Transform, &SnowFlake), Without<Player>>,
) {
    let Ok(player) = player.get_single() else { return; };
    let dt = time.delta_secs().min(0.05);
    let wind = (time.elapsed_secs() * 0.12).sin() * 1.6;
    for (mut transform, flake) in &mut flakes {
        transform.translation += (flake.drift + Vec3::X * wind) * dt;
        let offset = transform.translation - player.translation;
        if transform.translation.y < player.translation.y - 0.8 || offset.x.abs() > 38.0 || offset.z.abs() > 38.0 {
            let seed = transform.translation.x * 12.9898 + transform.translation.z * 4.1414;
            transform.translation = player.translation + Vec3::new(
                (seed * 1.7).sin() * 32.0,
                12.0 + (seed * 0.73).sin().abs() * 13.0,
                (seed * 2.3).cos() * 32.0,
            );
        }
    }
}

pub fn decay_noise(time: Res<Time>, mut noise: ResMut<WorldNoise>) {
    noise.loudness = (noise.loudness - 48.0 * time.delta_secs()).max(0.0);
}

fn spawn_supply(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    position: Vec3,
    kind: SupplyKind,
    material: &Handle<StandardMaterial>,
) {
    let label = match kind {
        SupplyKind::Ammunition => "ЯЩИК БОЕПРИПАСОВ",
        SupplyKind::Medical => "АПТЕЧКА",
    };
    commands.spawn((
        PbrBundle {
            mesh: Mesh3d(meshes.add(Cuboid::new(0.9, 0.65, 0.65))),
            material: MeshMaterial3d(material.clone()),
            transform: Transform::from_translation(position + Vec3::Y * 0.36),
            ..default()
        },
        FieldSupply { kind, collected: false },
        Name::new(label),
    ));
}

fn spawn_ruined_cabin(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    wood: &Handle<StandardMaterial>,
    metal: &Handle<StandardMaterial>,
    dark: &Handle<StandardMaterial>,
    origin: Vec3,
) {
    // Wall sections deliberately leave a door and two window apertures; props furnish a usable route.
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(0.0, 0.15, 0.0), Vec3::new(10.0, 0.3, 8.0), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(-4.85, 1.75, 0.0), Vec3::new(0.3, 3.2, 8.0), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(4.85, 1.75, 0.0), Vec3::new(0.3, 3.2, 8.0), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(0.0, 1.75, 3.85), Vec3::new(10.0, 3.2, 0.3), true);
    // Front wall split around a narrow entry and a framed observation window.
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(-3.05, 1.75, -3.85), Vec3::new(3.6, 3.2, 0.3), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(1.05, 1.75, -3.85), Vec3::new(2.1, 3.2, 0.3), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(4.5, 1.75, -3.85), Vec3::new(0.6, 3.2, 0.3), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(-0.65, 2.85, -3.85), Vec3::new(1.3, 1.0, 0.3), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(3.1, 1.25, -3.85), Vec3::new(2.2, 0.35, 0.3), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(3.1, 2.55, -3.85), Vec3::new(2.2, 0.45, 0.3), true);
    // Sloped roof panels, a partition, control desk, bunk and heater.
    spawn_rotated_box(commands, meshes, metal.clone(), origin + Vec3::new(-2.5, 3.45, 0.0), Vec3::new(5.8, 0.24, 8.7), Quat::from_rotation_z(-0.28));
    spawn_rotated_box(commands, meshes, metal.clone(), origin + Vec3::new(2.5, 3.45, 0.0), Vec3::new(5.8, 0.24, 8.7), Quat::from_rotation_z(0.28));
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(1.25, 1.5, 0.2), Vec3::new(0.18, 2.8, 5.8), true);
    spawn_box(commands, meshes, dark.clone(), origin + Vec3::new(-2.1, 0.85, -1.9), Vec3::new(2.5, 0.16, 1.0), true);
    spawn_box(commands, meshes, dark.clone(), origin + Vec3::new(-2.1, 1.35, -2.3), Vec3::new(0.75, 0.9, 0.65), true);
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(3.05, 0.55, 2.0), Vec3::new(2.8, 0.7, 1.4), true);
    spawn_box(commands, meshes, dark.clone(), origin + Vec3::new(-3.7, 1.1, 1.6), Vec3::new(0.65, 1.8, 0.65), true);
    // Snow lip overhang and a broken, non-uniform awning above the entry.
    spawn_box(commands, meshes, wood.clone(), origin + Vec3::new(-0.65, 3.15, -4.15), Vec3::new(4.2, 0.16, 1.2), true);
}

fn spawn_rotated_box(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
    rotation: Quat,
) {
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(material),
        Transform { translation: position, rotation, ..default() },
        GlobalTransform::default(),
        RigidBody::Fixed,
        Collider::cuboid(size.x * 0.5, size.y * 0.5, size.z * 0.5),
    ));
}
