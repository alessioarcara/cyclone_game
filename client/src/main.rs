// Bevy queries are long types by nature.
#![allow(clippy::type_complexity)]

mod asset_loader;
mod camera;
mod game;
mod menu;

use bevy::prelude::*;
use {asset_loader::AssetLoaderPlugin, camera::CameraPlugin, game::GamePlugin, menu::MenuPlugin};

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
enum GameState {
    #[default]
    Menu,
    InGame,
}

fn main() {
    App::new()
        // Bevy built-ins.
        .add_plugins(
            DefaultPlugins
                // Pixel art: no texture smoothing.
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Cyclone Combat".into(),
                        resolution: (960, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(Color::BLACK))
        .init_state::<GameState>()
        // User defined plugins.
        .add_plugins((CameraPlugin, AssetLoaderPlugin, MenuPlugin, GamePlugin))
        .run();
}
