mod patrol;

use bevy::prelude::*;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, patrol::spawn_patrol);
        app.add_systems(Update, patrol::think);
    }
}

#[derive(Component)]
pub struct Hostile {
    pub health: f32,
    pub alert: f32,
    pub last_known_position: Vec3,
}
