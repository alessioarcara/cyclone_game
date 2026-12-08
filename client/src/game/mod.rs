mod collision;
pub mod map;
mod player;
mod weapon;

use bevy::prelude::*;
use {collision::CollisionPlugin, map::MapPlugin, player::PlayerPlugin, weapon::WeaponPlugin};

use crate::GameState;

/// Simulation rate. Everything that changes game state runs in `FixedUpdate`
/// at this rate, so the outcome does not depend on the frame rate.
const TICKS_PER_SECOND: f64 = 60.;

/// Order of the simulation steps inside one tick.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimulationSet {
    Movement,
    Collision,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(TICKS_PER_SECOND))
            .configure_sets(
                FixedUpdate,
                (SimulationSet::Movement, SimulationSet::Collision)
                    .chain()
                    .run_if(in_state(GameState::InGame)),
            )
            .add_plugins((MapPlugin, PlayerPlugin, WeaponPlugin, CollisionPlugin))
            .add_systems(Update, back_to_menu.run_if(in_state(GameState::InGame)));
    }
}

fn back_to_menu(keys: Res<ButtonInput<KeyCode>>, mut game_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Escape) {
        game_state.set(GameState::Menu);
    }
}
