use bevy::prelude::*;
#[cfg(debug_assertions)]
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};

use crate::core::{FieldSupply, GameState, Objective, Player, SupplyKind};

#[derive(Component)]
pub(super) struct StatusText;

#[derive(Component)]
pub(super) struct HintText;

#[cfg(debug_assertions)]
#[derive(Component)]
pub(super) struct DevStats;

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((Camera2d, Camera {
        order: 1,
        clear_color: ClearColorConfig::None,
        ..default()
    }));

    commands.spawn((
        Text::new(""),
        TextFont { font_size: 19.0, ..default() },
        TextColor(Color::srgb(0.88, 0.92, 0.91)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(28.0),
            top: Val::Px(24.0),
            ..default()
        },
        StatusText,
    ));

    commands.spawn((
        Text::new(""),
        TextFont { font_size: 16.0, ..default() },
        TextColor(Color::srgb(0.92, 0.76, 0.48)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(35.0),
            top: Val::Percent(83.0),
            ..default()
        },
        HintText,
    ));

    commands.spawn((
        Text::new("+"),
        TextFont { font_size: 20.0, ..default() },
        TextColor(Color::srgba(0.9, 0.95, 0.94, 0.72)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            ..default()
        },
    ));

    #[cfg(debug_assertions)]
    commands.spawn((
        Text::new("ДИАГНОСТИКА"),
        TextFont { font_size: 13.0, ..default() },
        TextColor(Color::srgba(0.7, 0.9, 0.94, 0.85)),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(22.0),
            top: Val::Px(20.0),
            ..default()
        },
        DevStats,
    ));

    commands.spawn((
        Text::new("WHITEOUT  /  ПОЛЕВАЯ ОПЕРАЦИЯ   |   ESC: ОСВОБОДИТЬ МЫШЬ"),
        TextFont { font_size: 12.0, ..default() },
        TextColor(Color::srgba(0.75, 0.83, 0.85, 0.72)),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(22.0),
            bottom: Val::Px(20.0),
            ..default()
        },
    ));
}

pub fn update_hud(
    state: Res<GameState>,
    player: Query<&Transform, With<Player>>,
    objectives: Query<(&Transform, &Objective)>,
    supplies: Query<(&Transform, &FieldSupply)>,
    mut status: Query<&mut Text, (With<StatusText>, Without<HintText>)>,
    mut hint: Query<&mut Text, (With<HintText>, Without<StatusText>)>,
) {
    if let Ok(mut text) = status.get_single_mut() {
        let position = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
        text.0 = format!(
            "СТАТУС ПОЛЯ // СЕКТОР К-17\nЗДОРОВЬЕ {:03.0}%  ВЫНОСЛИВОСТЬ {:03.0}%\nВИНТОВКА {:02} / {:03}  АПТЕЧКИ {}\nУЛИКИ {}/3  КООРДИНАТЫ {:05.0} / {:05.0}",
            state.health,
            state.stamina,
            state.ammo,
            state.reserve_ammo,
            state.medkits,
            state.objectives,
            position.x + 130.0,
            position.z + 130.0,
        );
    }

    if let Ok(mut text) = hint.get_single_mut() {
        if state.health <= 0.0 {
            text.0 = "ВЫ ВЫВЕДЕНЫ ИЗ СТРОЯ - ENTER: ВОЗРОДИТЬСЯ НА КПП".into();
            return;
        }
        let position = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
        let near = objectives
            .iter()
            .find(|(transform, objective)| {
                !objective.collected && transform.translation.distance(position) < 3.2
            })
            .map(|(_, objective)| objective.label)
            .or_else(|| {
                supplies.iter().find_map(|(transform, supply)| {
                    if supply.collected || transform.translation.distance(position) >= 3.2 { return None; }
                    Some(match supply.kind {
                        SupplyKind::Ammunition => "ЯЩИК БОЕПРИПАСОВ (+60)",
                        SupplyKind::Medical => "АПТЕЧКА",
                    })
                })
            });
        text.0 = near
            .map(|label| format!("[ E ]  ДЕЙСТВИЕ  -  {label}"))
            .unwrap_or_else(|| {
                "WASD - ходьба | SHIFT - бег | CTRL - присесть | SPACE - прыжок\nЛКМ - огонь | R - перезарядка | Q - аптечка | E - действие".into()
            });
    }
}

#[cfg(debug_assertions)]
pub fn update_dev_stats(
    diagnostics: Res<DiagnosticsStore>,
    state: Res<GameState>,
    player: Query<&Transform, With<Player>>,
    mut text: Query<&mut Text, With<DevStats>>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);
    let frame_ms = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);
    let position = player.get_single().map(|transform| transform.translation).unwrap_or(Vec3::ZERO);
    if let Ok(mut text) = text.get_single_mut() {
        text.0 = format!(
            "ДИАГНОСТИКА | {fps:5.1} К/С | {frame_ms:4.1} мс\nПОЗИЦИЯ | {:6.1}, {:5.1}, {:6.1}\nСИМУЛЯЦИЯ | ЗД {:3.0}  ПАТРОНЫ {:02}/{:03}  АПТ {}",
            position.x,
            position.y,
            position.z,
            state.health,
            state.ammo,
            state.reserve_ammo,
            state.medkits,
        );
    }
}
