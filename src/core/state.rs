use bevy::prelude::*;

#[derive(Resource)]
pub struct GameState {
    pub health: f32,
    pub stamina: f32,
    pub ammo: u32,
    pub reserve_ammo: u32,
    pub medkits: u8,
    pub objectives: u8,
    pub paused: bool,
    pub sensitivity: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            health: 100.0,
            stamina: 100.0,
            ammo: 30,
            reserve_ammo: 120,
            medkits: 0,
            objectives: 0,
            paused: false,
            sensitivity: 0.0018,
        }
    }
}

#[derive(Resource, Default)]
pub struct WorldNoise {
    pub position: Vec3,
    pub loudness: f32,
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct FieldSupply {
    pub kind: SupplyKind,
    pub collected: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum SupplyKind {
    Ammunition,
    Medical,
}

#[derive(Component)]
pub struct Objective {
    pub label: &'static str,
    pub collected: bool,
}

#[cfg(test)]
mod tests {
    use super::GameState;

    #[test]
    fn new_field_run_has_full_resources_and_empty_objectives() {
        let state = GameState::default();
        assert_eq!(state.health, 100.0);
        assert_eq!(state.stamina, 100.0);
        assert_eq!(state.ammo, 30);
        assert_eq!(state.reserve_ammo, 120);
        assert_eq!(state.medkits, 0);
        assert_eq!(state.objectives, 0);
    }
}
