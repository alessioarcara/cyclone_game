use bevy::{prelude::*, render::view::window};

use crate::GameState;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), spawn_map);
    }
}

fn spawn_map(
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

    let map_string = "
    W W W W W W W W
    W . . . . . . W
    W . . . . . . W
    W . . . . . . W 
    W . . P . . . W
    W . . . . . . W
    W . . . . . . W
    W . . . . . . W
    W W W W W W W W
    ";

    for (y, row) in map_string.trim().split('\n').enumerate() {
        for (x, col) in row.trim().split(' ').enumerate() {
            commands.spawn(SpriteSheetBundle {
                atlas: TextureAtlas {
                    layout: layout_handle.clone(),
                    index: 0
                },
                sprite: Sprite::default(),
                texture: tiles_handle.clone(),
                transform: Transform {
                    translation: Vec3 {
                        x: x as f32 * TILE_SIZE, 
                        y: y as f32 * TILE_SIZE,
                        z: 0.0,
                    },
                    ..default()
                },
                ..default()
            });
        }
    }
}

