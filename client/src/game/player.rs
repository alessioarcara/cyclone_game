use bevy::prelude::*;

use crate::GameState;

// leverage predefined bevy built-in
#[derive(Component, Debug)]
pub struct Position {
    pub value: Vec2
}

#[derive(Component, Debug)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), spawn_player);
        app.add_systems(Update, move_player.run_if(in_state(GameState::InGame)));
    }
}

fn spawn_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlases: ResMut<Assets<TextureAtlasLayout>>,
) {
    const NUM_COLUMNS: usize = 14;
    const NUM_ROWS: usize = 11;
    const TILE_SIZE: f32 = 64.0;

    let tiles_handle = asset_server.load("tileset.png");
    let layout = TextureAtlasLayout::from_grid(Vec2::new(TILE_SIZE, TILE_SIZE), NUM_COLUMNS, NUM_ROWS, None, None);
    let layout_handle = atlases.add(layout);

    commands.spawn((SpriteSheetBundle {
        atlas: TextureAtlas {
            layout: layout_handle.clone(),
            index: 112
        },
        sprite: Sprite::default(),
        texture: tiles_handle.clone(),
        transform: Transform {
            translation: Vec3 {
                x: 0.0, 
                y: 0.0,
                z: 1.0,
            },
            ..default()
        },
        ..default()
    }, Player{}));
}

fn move_player(
    mut query: Query<&mut Transform, With<Player>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if let Ok(mut transform) = query.get_single_mut() {
        if keys.pressed(KeyCode::KeyW) {
            transform.translation.y += 1.;
        } else if keys.pressed(KeyCode::KeyA) {
            transform.translation.x -= 1.;
        } else if keys.pressed(KeyCode::KeyD) {
            transform.translation.x += 1.;
        } else if keys.pressed(KeyCode::KeyS) {
            transform.translation.y -= 1.;
        }
    } 
}

