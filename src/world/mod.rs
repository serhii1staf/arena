mod site;

use bevy::prelude::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, site::build_site);
        app.add_systems(Update, (site::objective_interaction, site::update_snowfall, site::decay_noise));
    }
}
