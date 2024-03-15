mod map;
mod player;

use bevy::prelude::*;
use {player::PlayerPlugin, map::MapPlugin};

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(MapPlugin)
            .add_plugins(PlayerPlugin);
    }
}
