use bevy::prelude::*;
use serde::Deserialize;

use crate::{asset_loader::ImageAssets, GameState};

/// Size of a tile on screen. The tileset is 16px and is drawn at twice its size.
pub const TILE_SIZE: f32 = 32.;
/// The layer whose tiles are solid. Every other layer is floor.
const WALL_LAYER: &str = "Tile Layer 2";

/// The map exported from Tiled, embedded in the binary.
const TILED_MAP: &str = include_str!("../../assets/tilemap.tmj");

/// The arena, as Tiled describes it.
#[derive(Resource, Deserialize)]
pub struct Arena {
    width: usize,
    height: usize,
    layers: Vec<Layer>,
}

#[derive(Deserialize)]
struct Layer {
    name: String,
    /// Tile ids, row by row from the top-left corner. 0 is an empty cell.
    data: Vec<usize>,
}

impl Arena {
    /// Size in world units. The bottom-left corner of the arena is the origin.
    pub fn size(&self) -> Vec2 {
        Vec2::new(self.width as f32, self.height as f32) * TILE_SIZE
    }

    /// Whether a circle overlaps a wall or leaves the arena.
    pub fn circle_hits_wall(&self, center: Vec2, radius: f32) -> bool {
        if center.cmplt(Vec2::splat(radius)).any() || center.cmpgt(self.size() - radius).any() {
            return true;
        }

        let min = ((center - radius) / TILE_SIZE).as_usizevec2();
        let max = ((center + radius) / TILE_SIZE).as_usizevec2();
        (min.y..=max.y).any(|y| {
            (min.x..=max.x).any(|x| {
                let tile_min = Vec2::new(x as f32, y as f32) * TILE_SIZE;
                let closest = center.clamp(tile_min, tile_min + TILE_SIZE);
                self.is_wall(x, y) && closest.distance_squared(center) < radius * radius
            })
        })
    }

    /// `x` and `y` count tiles from the bottom-left corner.
    fn is_wall(&self, x: usize, y: usize) -> bool {
        self.layers
            .iter()
            .filter(|layer| layer.name == WALL_LAYER)
            .any(|layer| layer.data[self.cell(x, y)] != 0)
    }

    /// Index in a layer's data. Tiled rows grow downwards, world y upwards.
    fn cell(&self, x: usize, y: usize) -> usize {
        (self.height - 1 - y) * self.width + x
    }
}

/// Depth of something standing at height `y`: what is lower on the screen is
/// drawn in front. Always above the floor, which is at depth 0.
pub fn y_sorted_z(y: f32) -> f32 {
    10. - y * 0.001
}

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        let arena: Arena =
            serde_json::from_str(TILED_MAP).expect("tilemap.tmj is not a valid Tiled map");

        app.insert_resource(arena)
            .add_systems(OnEnter(GameState::InGame), spawn_map);
    }
}

fn spawn_map(mut commands: Commands, arena: Res<Arena>, images: Res<ImageAssets>) {
    for layer in &arena.layers {
        for y in 0..arena.height {
            for x in 0..arena.width {
                let tile_id = layer.data[arena.cell(x, y)];
                if tile_id == 0 {
                    continue;
                }
                let bottom_left = Vec2::new(x as f32, y as f32) * TILE_SIZE;
                // Walls hide what stands behind them, the floor hides nothing.
                let z = if layer.name == WALL_LAYER {
                    y_sorted_z(bottom_left.y)
                } else {
                    0.
                };

                commands.spawn((
                    Sprite {
                        image: images.tileset.clone(),
                        texture_atlas: Some(TextureAtlas {
                            layout: images.tileset_layout.clone(),
                            // Tiled ids start at 1.
                            index: tile_id - 1,
                        }),
                        custom_size: Some(Vec2::splat(TILE_SIZE)),
                        ..default()
                    },
                    Transform::from_translation((bottom_left + TILE_SIZE / 2.).extend(z)),
                    DespawnOnExit(GameState::InGame),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f32 = TILE_SIZE / 2.;

    fn arena() -> Arena {
        serde_json::from_str(TILED_MAP).unwrap()
    }

    #[test]
    fn the_middle_of_the_arena_is_free() {
        assert!(!arena().circle_hits_wall(arena().size() / 2., RADIUS));
    }

    #[test]
    fn a_circle_stops_where_it_touches_the_left_wall() {
        // The left wall is the first column of tiles.
        let y = arena().size().y / 2.;
        assert!(!arena().circle_hits_wall(Vec2::new(TILE_SIZE + RADIUS, y), RADIUS));
        assert!(arena().circle_hits_wall(Vec2::new(TILE_SIZE + RADIUS - 1., y), RADIUS));
    }

    #[test]
    fn a_circle_outside_the_arena_hits() {
        assert!(arena().circle_hits_wall(Vec2::new(-100., -100.), RADIUS));
        assert!(arena().circle_hits_wall(arena().size() + 100., RADIUS));
    }
}
