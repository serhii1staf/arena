mod controller;

use bevy::prelude::*;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, controller::spawn_player);
        app.add_systems(Update, (controller::look, controller::move_player, controller::recover_stamina, controller::respawn, controller::use_medkit));
    }
}
