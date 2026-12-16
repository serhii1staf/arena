mod rifle;

use bevy::prelude::*;

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (rifle::spawn_rifle, rifle::fire, rifle::reload, rifle::animate_tracers));
    }
}
