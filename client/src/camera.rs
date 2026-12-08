use bevy::{camera::ScalingMode, prelude::*};

use crate::game::map::{Arena, TILE_SIZE};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera);
    }
}

fn spawn_camera(mut commands: Commands, arena: Res<Arena>) {
    let arena = arena.size();

    commands.spawn((
        Camera2d,
        // Keep the whole arena, plus half a tile of margin, in view at any
        // window size.
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: arena.x + TILE_SIZE,
                min_height: arena.y + TILE_SIZE,
            },
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation((arena / 2.).extend(0.)),
    ));
}
