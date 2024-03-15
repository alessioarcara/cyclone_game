mod menu;
mod game;
mod camera;
mod asset_loader;

use bevy::prelude::*;
use {camera::CameraPlugin, asset_loader::AssetLoaderPlugin, menu::MenuPlugin, game::GamePlugin};

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
enum GameState {
    #[default]
    Menu,
    InGame
}

fn main() {
    App::new()
        // Bevy built-ins.
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        // User defined plugins.
        .add_plugins((CameraPlugin, AssetLoaderPlugin, MenuPlugin, GamePlugin))
        .run();
}
