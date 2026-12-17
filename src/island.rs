use bevy::{
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    pbr::NotShadowCaster,
    prelude::*,
    render::{
        mesh::Indices,
        render_asset::RenderAssetUsages,
        render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
    },
};

use crate::player::{island_height, FootprintAssets, PlayerCamera};

pub struct IslandPlugin;

impl Plugin for IslandPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_island)
            .add_systems(Update, (animate_ocean, animate_palms, animate_clouds, animate_gulls, animate_fish, animate_fog));
    }
}

#[derive(Component)]
struct OceanSurface {
    mesh: Handle<Mesh>,
    resolution: usize,
    extent: f32,
    timer: Timer,
}

#[derive(Component)]
struct PalmSway { phase: f32, strength: f32 }

#[derive(Component)]
struct CloudDrift { phase: f32, speed: f32 }

#[derive(Component)]
struct GullFlight { phase: f32, radius: f32, height: f32 }

#[derive(Component)]
struct GullWing { phase: f32, side: f32 }

#[derive(Component)]
struct ReefFish { phase: f32, radius: f32, height: f32, speed: f32 }

#[derive(Component)]
struct TurtleSwim { phase: f32, origin: Vec3 }

#[derive(Component)]
struct MistDrift { phase: f32 }

fn build_island(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.74, 0.84, 1.0),
        brightness: 380.0,
        ..default()
    });

    let sky_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.67, 0.88),
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn(PbrBundle {
        mesh: Mesh3d(meshes.add(Sphere::new(850.0))),
        material: MeshMaterial3d(sky_material),
        transform: Transform::from_xyz(0.0, -30.0, 0.0),
        ..default()
    });

    let terrain = meshes.add(make_terrain_mesh(192));
    let surface_detail = images.add(make_surface_detail());
    let terrain_material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(surface_detail),
        perceptual_roughness: 0.96,
        ..default()
    });
    commands.spawn(PbrBundle {
        mesh: Mesh3d(terrain),
        material: MeshMaterial3d(terrain_material),
        ..default()
    });
    commands.insert_resource(FootprintAssets {
        mesh: meshes.add(Sphere::new(1.0)),
        material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.37, 0.29, 0.18),
            perceptual_roughness: 1.0,
            ..default()
        }),
    });

    let ocean_resolution = 192;
    let ocean_extent = 1_050.0;
    let ocean_mesh = meshes.add(make_ocean_mesh(ocean_resolution, ocean_extent, 0.0));
    let ocean_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.035, 0.35, 0.48, 0.76),
        metallic: 0.2,
        perceptual_roughness: 0.16,
        reflectance: 0.7,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        PbrBundle {
            mesh: Mesh3d(ocean_mesh.clone()),
            material: MeshMaterial3d(ocean_material),
            ..default()
        },
        OceanSurface {
            mesh: ocean_mesh,
            resolution: ocean_resolution,
            extent: ocean_extent,
            timer: Timer::from_seconds(1.0 / 24.0, TimerMode::Repeating),
        },
        NotShadowCaster,
    ));

    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 42_000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.86, -0.62, 0.0)),
        ..default()
    });
    commands.spawn(PbrBundle {
        mesh: Mesh3d(meshes.add(Sphere::new(13.0))),
        material: MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.58),
            emissive: Color::srgb(4.0, 3.0, 1.4).into(),
            unlit: true,
            ..default()
        })),
        transform: Transform::from_xyz(-285.0, 210.0, -390.0),
        ..default()
    });
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 1_800.0,
            range: 75.0,
            color: Color::srgb(1.0, 0.77, 0.48),
            shadows_enabled: false,
            ..default()
        },
        transform: Transform::from_xyz(-115.0, 78.0, -145.0),
        ..default()
    });

    spawn_clouds(&mut commands, &mut meshes, &mut materials);
    spawn_palms(&mut commands, &mut meshes, &mut materials);
    spawn_grass(&mut commands, &mut meshes, &mut materials);
    spawn_rocks(&mut commands, &mut meshes, &mut materials);
    spawn_crabs(&mut commands, &mut meshes, &mut materials);
    spawn_underwater_life(&mut commands, &mut meshes, &mut materials);
    spawn_gulls(&mut commands, &mut meshes, &mut materials);
    spawn_mist(&mut commands, &mut meshes, &mut materials);
}

fn make_terrain_mesh(resolution: usize) -> Mesh {
    let extent_x = 310.0;
    let extent_z = 285.0;
    let step_x = extent_x * 2.0 / resolution as f32;
    let step_z = extent_z * 2.0 / resolution as f32;
    let mut positions = Vec::with_capacity((resolution + 1) * (resolution + 1));
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());

    for z_index in 0..=resolution {
        let z = -extent_z + z_index as f32 * step_z;
        for x_index in 0..=resolution {
            let x = -extent_x + x_index as f32 * step_x;
            let height = island_height(x, z);
            let slope_x = (island_height(x + 0.6, z) - island_height(x - 0.6, z)) / 1.2;
            let slope_z = (island_height(x, z + 0.6) - island_height(x, z - 0.6)) / 1.2;
            let normal = Vec3::new(-slope_x, 1.0, -slope_z).normalize();
            positions.push([x, height, z]);
            normals.push(normal.to_array());
            colors.push(terrain_color(x, z, height));
            uvs.push([x * 0.13, z * 0.13]);
        }
    }

    let mut indices = Vec::with_capacity(resolution * resolution * 6);
    let row = resolution + 1;
    for z in 0..resolution {
        for x in 0..resolution {
            let a = (z * row + x) as u32;
            let b = a + 1;
            let c = a + row as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn make_surface_detail() -> Image {
    let size = 256;
    let mut image = Image::new_fill(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[255, 255, 255, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let mut seed = 0x14a5_0c77;
    for pixel in image.data.chunks_exact_mut(4) {
        let fine = (218.0 + next_random(&mut seed) * 37.0) as u8;
        let grain = if next_random(&mut seed) > 0.985 { 12 } else { 0 };
        let value = fine.saturating_sub(grain);
        pixel.copy_from_slice(&[value, value.saturating_add(1).min(255), value.saturating_add(3).min(255), 255]);
    }
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    image
}

fn terrain_color(x: f32, z: f32, height: f32) -> [f32; 4] {
    let grain = (x * 1.71).sin() * (z * 1.23).cos() * 0.035
        + (x * 0.39 + z * 0.64).sin() * 0.025;
    let wet_sand = [0.43, 0.36, 0.23];
    let dry_sand = [0.78, 0.64, 0.43];
    let grass = [0.19, 0.39, 0.20];
    let high_grass = [0.25, 0.43, 0.25];
    let rock = [0.43, 0.45, 0.39];
    let mut color = if height < 1.1 {
        mix_color(wet_sand, dry_sand, ((height + 0.2) / 1.3).clamp(0.0, 1.0))
    } else if height < 3.3 {
        mix_color(dry_sand, grass, ((height - 1.1) / 2.2).clamp(0.0, 1.0))
    } else {
        let grass_mix = (0.52 + 0.15 * (x * 0.043).sin() + 0.12 * (z * 0.051).cos()).clamp(0.0, 1.0);
        mix_color(grass, high_grass, grass_mix)
    };
    if height > 10.0 && ((x * 0.071).sin() * (z * 0.083).cos() > 0.73) {
        color = mix_color(color, rock, 0.56);
    }
    let variation = 1.0 + grain;
    [color[0] * variation, color[1] * variation, color[2] * variation, 1.0]
}

fn mix_color(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn make_ocean_mesh(resolution: usize, extent: f32, time: f32) -> Mesh {
    let step = extent * 2.0 / resolution as f32;
    let mut positions = Vec::with_capacity((resolution + 1) * (resolution + 1));
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(resolution * resolution * 6);
    for z_index in 0..=resolution {
        let z = -extent + z_index as f32 * step;
        for x_index in 0..=resolution {
            let x = -extent + x_index as f32 * step;
            let wave_1 = (x * 0.036 + time * 0.78).sin() * 0.21;
            let wave_2 = (z * 0.052 - time * 0.59).sin() * 0.15;
            let wave_3 = ((x + z) * 0.023 + time * 0.41).sin() * 0.11;
            let dx = (x * 0.036 + time * 0.78).cos() * 0.00756
                + ((x + z) * 0.023 + time * 0.41).cos() * 0.00253;
            let dz = (z * 0.052 - time * 0.59).cos() * 0.0078
                + ((x + z) * 0.023 + time * 0.41).cos() * 0.00253;
            let normal = Vec3::new(-dx, 1.0, -dz).normalize();
            let glint = (normal.x * 0.8 + normal.z * 0.6).abs() * 0.14;
            positions.push([x, wave_1 + wave_2 + wave_3 + 0.08, z]);
            normals.push(normal.to_array());
            colors.push([0.30 + glint, 0.77 + glint, 0.86 + glint, 0.84]);
        }
    }
    let row = resolution + 1;
    for z in 0..resolution {
        for x in 0..resolution {
            let a = (z * row + x) as u32;
            let b = a + 1;
            let c = a + row as u32;
            let d = c + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn animate_ocean(
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut surfaces: Query<&mut OceanSurface>,
) {
    for mut surface in &mut surfaces {
        surface.timer.tick(time.delta());
        if !surface.timer.just_finished() { continue; }
        let elapsed = time.elapsed_secs();
        if let Some(mesh) = meshes.get_mut(&surface.mesh) {
            *mesh = make_ocean_mesh(surface.resolution, surface.extent, elapsed);
        }
    }
}

#[derive(Default)]
struct Geometry {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Geometry {
    fn triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let start = self.positions.len() as u32;
        for point in [a, b, c] {
            self.positions.push(point.to_array());
            self.normals.push(normal.to_array());
            self.colors.push(color);
        }
        self.indices.extend_from_slice(&[start, start + 1, start + 2]);
    }

    fn double_triangle(&mut self, a: Vec3, b: Vec3, c: Vec3, color: [f32; 4]) {
        self.triangle(a, b, c, color);
        self.triangle(c, b, a, color);
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 4]) {
        self.triangle(a, b, c, color);
        self.triangle(a, c, d, color);
    }

    fn double_quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, color: [f32; 4]) {
        self.double_triangle(a, b, c, color);
        self.double_triangle(a, c, d, color);
    }

    fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

fn spawn_palms(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let positions = [
        (-52.0, 20.0), (-34.0, 45.0), (-12.0, 55.0), (15.0, 58.0), (42.0, 40.0), (66.0, 18.0),
        (-72.0, -8.0), (-50.0, -28.0), (-25.0, -42.0), (3.0, -48.0), (32.0, -42.0), (62.0, -25.0),
        (-87.0, 45.0), (85.0, 48.0), (-86.0, -47.0), (80.0, -58.0), (-38.0, 78.0), (35.0, 82.0),
        (-60.0, 65.0), (57.0, 67.0), (-94.0, 4.0), (96.0, -5.0), (-13.0, -75.0), (18.0, -82.0),
        (-105.0, 35.0), (108.0, 38.0), (-108.0, -36.0), (110.0, -34.0), (-40.0, -90.0), (42.0, -92.0),
        (-4.0, 28.0), (23.0, 18.0), (-28.0, 6.0), (48.0, -7.0), (-58.0, 0.0), (7.0, -20.0),
    ];
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.84,
        ..default()
    });
    for (index, (x, z)) in positions.into_iter().enumerate() {
        let ground = island_height(x, z);
        if ground < 0.8 { continue; }
        let phase = index as f32 * 2.31;
        let height = 7.5 + (index % 6) as f32 * 0.72;
        let mut geometry = Geometry::default();
        add_palm(&mut geometry, Vec3::ZERO, height, phase);
        commands.spawn((
            PbrBundle {
                mesh: Mesh3d(meshes.add(geometry.into_mesh())),
                material: MeshMaterial3d(material.clone()),
                transform: Transform::from_xyz(x, ground, z),
                ..default()
            },
            PalmSway { phase, strength: 0.018 + (index % 4) as f32 * 0.004 },
        ));
    }
}

fn add_palm(geometry: &mut Geometry, base: Vec3, height: f32, phase: f32) {
    let sides = 9;
    let rings = 8;
    let mut ring_points = Vec::with_capacity(rings + 1);
    for ring in 0..=rings {
        let t = ring as f32 / rings as f32;
        let center = base + Vec3::new(0.48 * t * t * (phase * 0.53).sin(), height * t, 0.38 * t * t * (phase * 0.37).cos());
        let radius = 0.34 * (1.0 - t * 0.62);
        let mut points = Vec::with_capacity(sides);
        for side in 0..sides {
            let angle = std::f32::consts::TAU * side as f32 / sides as f32;
            points.push(center + Vec3::new(angle.cos() * radius, 0.0, angle.sin() * radius));
        }
        ring_points.push(points);
    }
    for ring in 0..rings {
        let color = if ring % 2 == 0 { [0.31, 0.20, 0.10, 1.0] } else { [0.39, 0.26, 0.12, 1.0] };
        for side in 0..sides {
            let next = (side + 1) % sides;
            geometry.quad(
                ring_points[ring][side], ring_points[ring + 1][side],
                ring_points[ring + 1][next], ring_points[ring][next], color,
            );
        }
    }

    let crown = base + Vec3::new(0.48 * (phase * 0.53).sin(), height, 0.38 * (phase * 0.37).cos());
    for leaf in 0..9 {
        let angle = phase + leaf as f32 * std::f32::consts::TAU / 9.0;
        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());
        let length = 4.3 + (leaf % 3) as f32 * 0.55;
        for segment in 0..9 {
            let t0 = segment as f32 / 9.0;
            let t1 = (segment + 1) as f32 / 9.0;
            let centerline = |t: f32| crown + direction * (length * t) + Vec3::Y * (1.35 * (t * std::f32::consts::PI).sin() - 2.7 * t * t);
            let side = direction.cross(Vec3::Y).normalize_or_zero();
            let width0 = 0.57 * (std::f32::consts::PI * t0).sin().max(0.04);
            let width1 = 0.57 * (std::f32::consts::PI * t1).sin().max(0.025);
            let a = centerline(t0) - side * width0;
            let b = centerline(t0);
            let c = centerline(t1);
            let d = centerline(t1) - side * width1;
            let e = centerline(t0) + side * width0;
            let f = centerline(t1) + side * width1;
            let green = if leaf % 3 == 0 { [0.19, 0.43, 0.17, 1.0] } else { [0.27, 0.54, 0.20, 1.0] };
            geometry.double_quad(a, b, c, d, green);
            geometry.double_quad(b, e, f, c, green);
        }
    }
}

fn spawn_grass(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut geometry = Geometry::default();
    let mut seed = 0x9283_7411u32;
    for tuft in 0..4_200 {
        let x = random_range(&mut seed, -100.0, 100.0);
        let z = random_range(&mut seed, -96.0, 96.0);
        let ground = island_height(x, z);
        if ground < 2.7 || (x.abs() < 14.0 && z > 52.0) { continue; }
        let count = 3 + (next_random(&mut seed) * 3.0) as usize;
        for blade in 0..count {
            let angle = next_random(&mut seed) * std::f32::consts::TAU;
            let height = 0.22 + next_random(&mut seed) * 0.52;
            let width = 0.035 + next_random(&mut seed) * 0.035;
            let center = Vec3::new(x, ground + 0.015, z);
            let side = Vec3::new(angle.cos(), 0.0, angle.sin()) * width;
            let lean = Vec3::new(angle.sin(), 0.0, angle.cos()) * (height * 0.23);
            let color = if (tuft + blade) % 4 == 0 { [0.27, 0.48, 0.19, 1.0] } else { [0.15, 0.34, 0.13, 1.0] };
            geometry.double_triangle(center - side, center + side, center + Vec3::Y * height + lean, color);
        }
    }
    let material = materials.add(StandardMaterial { base_color: Color::WHITE, cull_mode: None, ..default() });
    commands.spawn((PbrBundle {
        mesh: Mesh3d(meshes.add(geometry.into_mesh())),
        material: MeshMaterial3d(material),
        ..default()
    }, NotShadowCaster));
}

fn spawn_rocks(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let rock_mesh = meshes.add(Sphere::new(1.0));
    let rock_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.39, 0.43, 0.42),
        perceptual_roughness: 0.94,
        ..default()
    });
    let dark_rock = materials.add(StandardMaterial {
        base_color: Color::srgb(0.22, 0.30, 0.31),
        perceptual_roughness: 0.98,
        ..default()
    });
    let mut seed = 0x3a17_5511u32;
    for index in 0..96 {
        let angle = index as f32 * 2.399;
        let radius = 88.0 + next_random(&mut seed) * 48.0;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius * 0.8;
        let ground = island_height(x, z);
        if ground > 1.6 { continue; }
        let scale = Vec3::new(0.7 + next_random(&mut seed) * 2.3, 0.45 + next_random(&mut seed) * 1.3, 0.8 + next_random(&mut seed) * 2.1);
        commands.spawn(PbrBundle {
            mesh: Mesh3d(rock_mesh.clone()),
            material: MeshMaterial3d(if index % 4 == 0 { dark_rock.clone() } else { rock_mat.clone() }),
            transform: Transform::from_xyz(x, ground + scale.y * 0.35, z)
                .with_scale(scale)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, next_random(&mut seed), next_random(&mut seed), next_random(&mut seed))),
            ..default()
        });
    }
}

fn spawn_crabs(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let shell = meshes.add(Sphere::new(0.27));
    let limb = meshes.add(Cuboid::new(0.28, 0.055, 0.07));
    let claw = meshes.add(Sphere::new(0.12));
    let shell_material = materials.add(StandardMaterial { base_color: Color::srgb(0.72, 0.28, 0.15), perceptual_roughness: 0.72, ..default() });
    let leg_material = materials.add(StandardMaterial { base_color: Color::srgb(0.47, 0.18, 0.12), perceptual_roughness: 0.78, ..default() });
    for index in 0..22 {
        let angle = index as f32 * 2.399;
        let radius = 139.0 + (index % 4) as f32 * 1.8;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius * 0.76;
        let ground = island_height(x, z);
        if !(0.2..=1.9).contains(&ground) { continue; }
        commands.spawn(SpatialBundle::from_transform(
            Transform::from_xyz(x, ground + 0.13, z).with_rotation(Quat::from_rotation_y(-angle)),
        )).with_children(|crab| {
            crab.spawn(PbrBundle {
                mesh: Mesh3d(shell.clone()),
                material: MeshMaterial3d(shell_material.clone()),
                transform: Transform::from_scale(Vec3::new(1.3, 0.63, 0.9)),
                ..default()
            });
            for leg in 0..6 {
                let side = if leg % 2 == 0 { -1.0 } else { 1.0 };
                let row = (leg / 2) as f32 - 0.5;
                crab.spawn(PbrBundle {
                    mesh: Mesh3d(limb.clone()),
                    material: MeshMaterial3d(leg_material.clone()),
                    transform: Transform::from_xyz(side * 0.25, -0.08, row * 0.24)
                        .with_rotation(Quat::from_rotation_y(side * 0.48)),
                    ..default()
                });
            }
            for side in [-1.0, 1.0] {
                crab.spawn(PbrBundle {
                    mesh: Mesh3d(claw.clone()),
                    material: MeshMaterial3d(shell_material.clone()),
                    transform: Transform::from_xyz(side * 0.33, 0.03, -0.26)
                        .with_scale(Vec3::new(0.82, 0.72, 0.82)),
                    ..default()
                });
            }
        });
    }
}

fn spawn_underwater_life(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mut kelp = Geometry::default();
    for index in 0..230 {
        let angle = index as f32 * 2.399;
        let radius = 168.0 + (index % 9) as f32 * 5.2;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius * 0.77;
        let ground = island_height(x, z).min(-1.6);
        for frond in 0..4 {
            let a = angle + frond as f32 * 1.57;
            let height = 1.3 + ((index + frond * 7) % 8) as f32 * 0.42;
            let root = Vec3::new(x, ground + 0.08, z);
            let side = Vec3::new(a.cos(), 0.0, a.sin()) * 0.11;
            let tip = root + Vec3::new(a.cos() * (0.35 + height * 0.22), height, a.sin() * (0.35 + height * 0.22));
            let middle = root.lerp(tip, 0.55) + Vec3::new(a.sin() * 0.22, 0.1, -a.cos() * 0.22);
            let color = if frond % 2 == 0 { [0.08, 0.31, 0.23, 1.0] } else { [0.10, 0.42, 0.29, 1.0] };
            kelp.double_quad(root - side, root + side, middle + side * 0.7, middle - side * 0.7, color);
            kelp.double_quad(middle - side * 0.7, middle + side * 0.7, tip, tip, color);
        }
    }
    let kelp_mat = materials.add(StandardMaterial { base_color: Color::WHITE, cull_mode: None, ..default() });
    commands.spawn(PbrBundle {
        mesh: Mesh3d(meshes.add(kelp.into_mesh())),
        material: MeshMaterial3d(kelp_mat),
        ..default()
    });

    let coral_round = meshes.add(Sphere::new(0.68));
    let coral_branch = meshes.add(Cone::new(0.24, 1.25));
    let coral_materials = [
        materials.add(StandardMaterial { base_color: Color::srgb(0.91, 0.34, 0.26), perceptual_roughness: 0.7, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.83, 0.61, 0.27), perceptual_roughness: 0.72, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.53, 0.37, 0.72), perceptual_roughness: 0.68, ..default() }),
    ];
    for index in 0..32 {
        let angle = index as f32 * 2.399;
        let radius = 174.0 + (index % 5) as f32 * 5.0;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius * 0.77;
        let floor = island_height(x, z).min(-1.5);
        let material = coral_materials[index % coral_materials.len()].clone();
        commands.spawn(SpatialBundle::from_transform(Transform::from_xyz(x, floor, z)))
            .with_children(|reef| {
                reef.spawn(PbrBundle {
                    mesh: Mesh3d(coral_round.clone()),
                    material: MeshMaterial3d(material.clone()),
                    transform: Transform::from_xyz(0.0, 0.28, 0.0)
                        .with_scale(Vec3::new(1.2, 0.55, 0.92)),
                    ..default()
                });
                for branch in 0..4 {
                    let theta = branch as f32 * std::f32::consts::TAU / 4.0;
                    reef.spawn(PbrBundle {
                        mesh: Mesh3d(coral_branch.clone()),
                        material: MeshMaterial3d(material.clone()),
                        transform: Transform::from_xyz(theta.cos() * 0.34, 0.72, theta.sin() * 0.34)
                            .with_rotation(Quat::from_rotation_z(theta.cos() * 0.35)
                                * Quat::from_rotation_x(theta.sin() * 0.35)),
                        ..default()
                    });
                }
            });
    }

    let fish_body = meshes.add(Sphere::new(0.32));
    let fish_tail = meshes.add(Cone::new(0.23, 0.42));
    let fish_gold = materials.add(StandardMaterial { base_color: Color::srgb(0.94, 0.55, 0.17), metallic: 0.05, perceptual_roughness: 0.32, ..default() });
    let fish_blue = materials.add(StandardMaterial { base_color: Color::srgb(0.14, 0.53, 0.68), metallic: 0.08, perceptual_roughness: 0.28, ..default() });
    for index in 0..28 {
        let phase = index as f32 * 0.71;
        let radius = 172.0 + (index % 6) as f32 * 6.8;
        let height = -1.5 - (index % 5) as f32 * 0.62;
        let body_mat = if index % 4 == 0 { fish_gold.clone() } else { fish_blue.clone() };
        commands.spawn((
            SpatialBundle::from_transform(Transform::from_xyz(phase.cos() * radius, height, phase.sin() * radius * 0.76)),
            ReefFish { phase, radius, height, speed: 0.18 + (index % 4) as f32 * 0.05 },
        )).with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: Mesh3d(fish_body.clone()),
                material: MeshMaterial3d(body_mat.clone()),
                transform: Transform::from_scale(Vec3::new(0.72, 0.54, 1.55)),
                ..default()
            });
            parent.spawn(PbrBundle {
                mesh: Mesh3d(fish_tail.clone()),
                material: MeshMaterial3d(body_mat),
                transform: Transform::from_xyz(0.0, 0.0, 0.48)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.72, 0.68, 0.5)),
                ..default()
            });
        });
    }

    let turtle_shell = meshes.add(Sphere::new(0.65));
    let turtle_body = meshes.add(Sphere::new(0.38));
    let shell_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.19, 0.28, 0.18), perceptual_roughness: 0.72, ..default() });
    let skin_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.37, 0.53, 0.30), perceptual_roughness: 0.67, ..default() });
    for (index, (x, z)) in [(-176.0, 42.0), (166.0, -58.0), (-88.0, -137.0)].into_iter().enumerate() {
        commands.spawn((
            SpatialBundle::from_transform(Transform::from_xyz(x, -2.4, z)),
            TurtleSwim { phase: index as f32 * 2.4, origin: Vec3::new(x, -2.4, z) },
        )).with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: Mesh3d(turtle_body.clone()),
                material: MeshMaterial3d(skin_mat.clone()),
                transform: Transform::from_xyz(0.0, 0.0, -0.25).with_scale(Vec3::new(0.62, 0.33, 1.25)),
                ..default()
            });
            parent.spawn(PbrBundle {
                mesh: Mesh3d(turtle_shell.clone()),
                material: MeshMaterial3d(shell_mat.clone()),
                transform: Transform::from_xyz(0.0, 0.24, 0.0).with_scale(Vec3::new(1.0, 0.43, 1.2)),
                ..default()
            });
            for (fx, fz) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                parent.spawn(PbrBundle {
                    mesh: Mesh3d(turtle_body.clone()),
                    material: MeshMaterial3d(skin_mat.clone()),
                    transform: Transform::from_xyz(fx, -0.06, fz).with_scale(Vec3::new(0.32, 0.13, 0.42)),
                    ..default()
                });
            }
        });
    }
}

fn spawn_clouds(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let puff = meshes.add(Sphere::new(1.0));
    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.98, 1.0, 0.87),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        cull_mode: None,
        ..default()
    });
    for index in 0..18 {
        let phase = index as f32 * 2.17;
        let radius = 205.0 + (index % 5) as f32 * 34.0;
        let center = Vec3::new(phase.cos() * radius, 83.0 + (index % 4) as f32 * 15.0, phase.sin() * radius * 0.7);
        commands.spawn((
            SpatialBundle::from_transform(Transform::from_translation(center)),
            CloudDrift { phase, speed: 0.9 + (index % 4) as f32 * 0.22 },
        )).with_children(|parent| {
            for puff_index in 0..5 {
                let dx = (puff_index as f32 - 2.0) * 5.6;
                let y = (puff_index as f32 * 1.7).sin() * 1.3;
                parent.spawn(PbrBundle {
                    mesh: Mesh3d(puff.clone()),
                    material: MeshMaterial3d(cloud_mat.clone()),
                    transform: Transform::from_xyz(dx, y, (puff_index as f32 * 2.2).cos() * 1.7)
                        .with_scale(Vec3::new(8.0 + (puff_index % 2) as f32 * 2.0, 3.4, 5.3)),
                    ..default()
                });
            }
        });
    }
}

fn spawn_gulls(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let body_mesh = meshes.add(Sphere::new(0.25));
    let wing_mesh = meshes.add(Cuboid::new(1.4, 0.08, 0.34));
    let body_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.91, 0.92, 0.87), perceptual_roughness: 0.72, ..default() });
    let wing_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.78, 0.82, 0.81), perceptual_roughness: 0.78, ..default() });
    for index in 0..7 {
        let phase = index as f32 * 1.65;
        let radius = 42.0 + (index % 4) as f32 * 16.0;
        let height = 22.0 + (index % 3) as f32 * 4.0;
        commands.spawn((
            SpatialBundle::from_transform(Transform::from_xyz(phase.cos() * radius, height, phase.sin() * radius)),
            GullFlight { phase, radius, height },
        )).with_children(|parent| {
            parent.spawn(PbrBundle {
                mesh: Mesh3d(body_mesh.clone()),
                material: MeshMaterial3d(body_mat.clone()),
                transform: Transform::from_scale(Vec3::new(0.48, 0.42, 1.05)),
                ..default()
            });
            for side in [-1.0, 1.0] {
                parent.spawn((
                    PbrBundle {
                        mesh: Mesh3d(wing_mesh.clone()),
                        material: MeshMaterial3d(wing_mat.clone()),
                        transform: Transform::from_xyz(side * 0.72, 0.04, 0.02)
                            .with_rotation(Quat::from_rotation_z(side * 0.08)),
                        ..default()
                    },
                    GullWing { phase, side },
                ));
            }
            parent.spawn(PbrBundle {
                mesh: Mesh3d(meshes.add(Cone::new(0.11, 0.34))),
                material: MeshMaterial3d(materials.add(Color::srgb(0.93, 0.48, 0.08))),
                transform: Transform::from_xyz(0.0, -0.03, -0.3)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ..default()
            });
        });
    }
}

fn spawn_mist(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mist_mesh = meshes.add(Sphere::new(1.0));
    let mist_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.76, 0.90, 0.91, 0.10),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    for index in 0..10 {
        let phase = index as f32 * 1.94;
        let radius = 92.0 + (index % 4) as f32 * 11.0;
        commands.spawn((
            PbrBundle {
                mesh: Mesh3d(mist_mesh.clone()),
                material: MeshMaterial3d(mist_mat.clone()),
                transform: Transform::from_xyz(phase.cos() * radius, 5.0 + (index % 3) as f32 * 1.3, phase.sin() * radius * 0.72)
                    .with_scale(Vec3::new(18.0, 2.3, 13.0)),
                ..default()
            },
            MistDrift { phase },
        ));
    }
}

fn animate_palms(time: Res<Time>, mut palms: Query<(&mut Transform, &PalmSway)>) {
    for (mut transform, palm) in &mut palms {
        let sway = (time.elapsed_secs() * 0.58 + palm.phase).sin() * palm.strength;
        transform.rotation = Quat::from_rotation_z(sway)
            * Quat::from_rotation_x((time.elapsed_secs() * 0.43 + palm.phase).cos() * palm.strength * 0.55);
    }
}

fn animate_clouds(time: Res<Time>, mut clouds: Query<(&mut Transform, &CloudDrift)>) {
    for (mut transform, cloud) in &mut clouds {
        transform.translation.x += cloud.speed * time.delta_secs();
        transform.translation.z = cloud.phase.sin() * 160.0 + (time.elapsed_secs() * 0.025 + cloud.phase).sin() * 10.0;
        if transform.translation.x > 380.0 { transform.translation.x = -380.0; }
    }
}

fn animate_gulls(
    time: Res<Time>,
    mut birds: Query<
        (&mut Transform, &GullFlight),
        (With<GullFlight>, Without<GullWing>),
    >,
    mut wings: Query<
        (&mut Transform, &GullWing),
        (With<GullWing>, Without<GullFlight>),
    >,
) {
    for (mut transform, bird) in &mut birds {
        let angle = time.elapsed_secs() * 0.055 + bird.phase;
        let position = Vec3::new(angle.cos() * bird.radius, bird.height + (angle * 2.0).sin() * 1.7, angle.sin() * bird.radius);
        let tangent = Vec3::new(-angle.sin(), 0.0, angle.cos());
        transform.translation = position;
        transform.look_to(tangent, Vec3::Y);
    }
    for (mut transform, wing) in &mut wings {
        let flap = (time.elapsed_secs() * 6.2 + wing.phase).sin() * 0.23;
        transform.rotation = Quat::from_rotation_z(wing.side * (0.08 + flap));
    }
}

fn animate_fish(
    time: Res<Time>,
    mut fish: Query<(&mut Transform, &ReefFish), (With<ReefFish>, Without<TurtleSwim>)>,
    mut turtles: Query<(&mut Transform, &TurtleSwim), (With<TurtleSwim>, Without<ReefFish>)>,
) {
    for (mut transform, fish) in &mut fish {
        let angle = time.elapsed_secs() * fish.speed + fish.phase;
        transform.translation = Vec3::new(angle.cos() * fish.radius, fish.height + (angle * 2.8).sin() * 0.16, angle.sin() * fish.radius * 0.76);
        transform.look_to(Vec3::new(-angle.sin(), 0.0, angle.cos() * 0.76), Vec3::Y);
    }
    for (mut transform, turtle) in &mut turtles {
        let angle = time.elapsed_secs() * 0.08 + turtle.phase;
        transform.translation = turtle.origin + Vec3::new(angle.cos() * 1.8, angle.sin() * 0.13, angle.sin() * 2.6);
        transform.rotation = Quat::from_rotation_y(-angle);
    }
}

fn animate_fog(
    time: Res<Time>,
    mut fog: Query<(&mut Transform, &MistDrift), (With<MistDrift>, Without<PlayerCamera>)>,
    player: Query<&Transform, With<PlayerCamera>>,
) {
    let player_position = player.get_single().map(|transform| transform.translation).unwrap_or(Vec3::ZERO);
    for (mut transform, mist) in &mut fog {
        let t = time.elapsed_secs() * 0.025 + mist.phase;
        transform.translation.x += t.sin() * time.delta_secs() * 0.35;
        transform.translation.z += t.cos() * time.delta_secs() * 0.25;
        let offset = Vec2::new(transform.translation.x - player_position.x, transform.translation.z - player_position.z);
        if offset.length() > 170.0 {
            transform.translation.x = player_position.x + mist.phase.cos() * 115.0;
            transform.translation.z = player_position.z + mist.phase.sin() * 100.0;
        }
    }
}

fn next_random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 8) as f32) / ((u32::MAX >> 8) as f32)
}

fn random_range(seed: &mut u32, min: f32, max: f32) -> f32 {
    min + next_random(seed) * (max - min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_system_queries_are_disjoint_and_runnable() {
        let mut world = World::new();
        world.insert_resource(Time::default());
        let mut schedule = Schedule::default();
        schedule.add_systems((animate_palms, animate_clouds, animate_gulls, animate_fish, animate_fog).chain());
        schedule.run(&mut world);
    }
}
