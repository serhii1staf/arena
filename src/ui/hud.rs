use bevy::prelude::*;
use crate::core::{GameState, Objective, Player};

#[derive(Component)]
struct StatusText;

#[derive(Component)]
struct HintText;

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn(Camera2dBundle {
        camera: Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        ..default()
    });
    commands.spawn((TextBundle::from_section("", TextStyle {
        font_size: 19.0,
        color: Color::srgb(0.88, 0.92, 0.91),
        ..default()
    }).with_style(Style {
        position_type: PositionType::Absolute,
        left: Val::Px(28.0), top: Val::Px(24.0),
        ..default()
    }), StatusText));
    commands.spawn((TextBundle::from_section("", TextStyle {
        font_size: 16.0,
        color: Color::srgb(0.92, 0.76, 0.48),
        ..default()
    }).with_style(Style {
        position_type: PositionType::Absolute,
        left: Val::Percent(35.0), top: Val::Percent(83.0),
        ..default()
    }), HintText));
    commands.spawn(TextBundle::from_section("+", TextStyle { font_size: 20.0, color: Color::srgba(0.9, 0.95, 0.94, 0.72), ..default() }).with_style(Style {
        position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Percent(50.0), ..default()
    }));
    commands.spawn(TextBundle::from_section("WHITEOUT  /  FIELD OPERATION   •   ESC: RELEASE MOUSE", TextStyle { font_size: 12.0, color: Color::srgba(0.75, 0.83, 0.85, 0.72), ..default() }).with_style(Style {
        position_type: PositionType::Absolute, right: Val::Px(22.0), bottom: Val::Px(20.0), ..default()
    }));
}

pub fn update_hud(
    state: Res<GameState>,
    player: Query<&Transform, With<Player>>,
    objectives: Query<(&Transform, &Objective)>,
    mut status: Query<&mut Text, (With<StatusText>, Without<HintText>)>,
    mut hint: Query<&mut Text, (With<HintText>, Without<StatusText>)>,
) {
    if let Ok(mut text) = status.get_single_mut() {
        let position = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
        text.sections[0].value = format!(
            "FIELD STATUS  //  SECTOR K-17\nHEALTH  {:03.0}%     STAMINA  {:03.0}%\nRIFLE    {:02} / {:03}       EVIDENCE  {}/3\nGRID     {:05.0}  /  {:05.0}",
            state.health, state.stamina, state.ammo, state.reserve_ammo, state.objectives, position.x + 130.0, position.z + 130.0
        );
    }
    if let Ok(mut text) = hint.get_single_mut() {
        if state.health <= 0.0 {
            text.sections[0].value = "CASUALTY  —  PRESS ENTER TO REDEPLOY AT THE CHECKPOINT".into();
            return;
        }
        let position = player.get_single().map(|t| t.translation).unwrap_or(Vec3::ZERO);
        let near = objectives.iter().find(|(transform, objective)| !objective.collected && transform.translation.distance(position) < 3.2).map(|(_, o)| o.label);
        text.sections[0].value = near.map(|label| format!("[ E ]  INTERACT  —  {label}")).unwrap_or_else(|| "WASD move   •   SHIFT sprint   •   CTRL crouch   •   SPACE vault   •   LMB fire   •   R reload   •   E interact".into());
    }
}
