mod state;

use bevy::prelude::*;

pub use state::{FieldSupply, GameState, MainCamera, Objective, Player, SupplyKind, WorldNoise};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldNoise>();
        app.add_plugins((
            crate::world::WorldPlugin,
            crate::player::PlayerPlugin,
            crate::weapons::WeaponsPlugin,
            crate::ai::AiPlugin,
            crate::ui::UiPlugin,
        ));
    }
}
