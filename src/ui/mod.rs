mod hud;

use bevy::prelude::*;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hud::spawn_hud);
        app.add_systems(Update, hud::update_hud);
        #[cfg(debug_assertions)]
        app.add_systems(Update, hud::update_dev_stats);
    }
}
