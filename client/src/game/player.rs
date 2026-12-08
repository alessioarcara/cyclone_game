use bevy::{prelude::*, sprite::Anchor};

use super::{
    collision::Colliding,
    map::{y_sorted_z, Arena, TILE_SIZE},
    weapon::{Weapon, WeaponSprite},
    SimulationSet,
};
use crate::{asset_loader::ImageAssets, GameState};

pub const PLAYER_RADIUS: f32 = TILE_SIZE / 2.;
/// Distance covered in one simulation tick.
const PLAYER_SPEED: f32 = 1.;
/// Radians per simulation tick: two degrees, clockwise.
const WEAPON_ROTATION_SPEED: f32 = -2. * std::f32::consts::PI / 180.;
/// The knight frames are 16x28 and are drawn at twice their size.
const KNIGHT_SIZE: Vec2 = Vec2::new(32., 56.);

const IDLE: Animation = Animation {
    first: 0,
    frames: 4,
    fps: 4.,
};
const RUN: Animation = Animation {
    first: 4,
    frames: 4,
    fps: 15.,
};

#[derive(Component, Debug)]
pub struct Player;

/// The player driven by this machine's keyboard.
#[derive(Component, Debug)]
pub struct LocalPlayer;

/// Where the player is in the arena. This is the simulation state; the
/// `Transform` is only derived from it for drawing.
#[derive(Component, Debug, Clone, Copy)]
pub struct Position(pub Vec2);

/// What a player wants to do in the next simulation tick.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct PlayerInput {
    pub direction: Vec2,
    pub flip_weapon: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Animation {
    first: usize,
    frames: usize,
    fps: f32,
}

#[derive(Component)]
struct AnimationPlayer {
    animation: Animation,
    timer: Timer,
}

impl AnimationPlayer {
    fn new(animation: Animation) -> Self {
        Self {
            animation,
            timer: Timer::from_seconds(1. / animation.fps, TimerMode::Repeating),
        }
    }
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::InGame), spawn_players)
            .add_systems(FixedUpdate, move_players.in_set(SimulationSet::Movement))
            .add_systems(
                Update,
                (read_local_input, sync_transforms, animate_players)
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

fn spawn_players(mut commands: Commands, images: Res<ImageAssets>) {
    let local = spawn_player(&mut commands, &images, Vec2::new(160., 160.));
    commands.entity(local).insert(LocalPlayer);

    // A motionless opponent to hit, standing in for the remote player until
    // the game is networked again.
    spawn_player(&mut commands, &images, Vec2::new(224., 112.));
}

fn spawn_player(commands: &mut Commands, images: &ImageAssets, position: Vec2) -> Entity {
    commands
        .spawn((
            Player,
            Position(position),
            PlayerInput::default(),
            Colliding::default(),
            Weapon::new(WEAPON_ROTATION_SPEED),
            Sprite {
                image: images.knight.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: images.knight_layout.clone(),
                    index: IDLE.first,
                }),
                custom_size: Some(KNIGHT_SIZE),
                ..default()
            },
            // The position is the centre of the body circle, a quarter of the
            // way up the sprite.
            Anchor(Vec2::new(0., -0.25)),
            AnimationPlayer::new(IDLE),
            Transform::from_translation(position.extend(y_sorted_z(position.y))),
            DespawnOnExit(GameState::InGame),
            children![(
                WeaponSprite,
                Sprite {
                    image: images.sword.clone(),
                    custom_size: Some(Weapon::SPRITE_SIZE),
                    ..default()
                },
                // The hilt sits on the player and the blade points outwards.
                Anchor::BOTTOM_CENTER,
                // Just in front of its player, without jumping over a wall.
                Transform::from_xyz(0., 0., 0.0005),
            )],
        ))
        .id()
}

/// Samples the keyboard every frame. A key press is kept until the next
/// simulation tick has used it, so presses between two ticks are not lost.
fn read_local_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut input: Single<&mut PlayerInput, With<LocalPlayer>>,
) {
    let pressed = |codes: [KeyCode; 2]| f32::from(keys.any_pressed(codes));
    input.direction = Vec2::new(
        pressed([KeyCode::ArrowRight, KeyCode::KeyD])
            - pressed([KeyCode::ArrowLeft, KeyCode::KeyA]),
        pressed([KeyCode::ArrowUp, KeyCode::KeyW]) - pressed([KeyCode::ArrowDown, KeyCode::KeyS]),
    );
    input.flip_weapon |= keys.just_pressed(KeyCode::Space);
}

fn move_players(
    arena: Res<Arena>,
    mut players: Query<(&mut Position, &PlayerInput), With<Player>>,
) {
    for (mut position, input) in &mut players {
        let step = input.direction.normalize_or_zero() * PLAYER_SPEED;

        // One axis at a time, so the player slides along a wall instead of
        // stopping dead.
        for axis_step in [Vec2::new(step.x, 0.), Vec2::new(0., step.y)] {
            let target = position.0 + axis_step;
            if !arena.circle_hits_wall(target, PLAYER_RADIUS) {
                position.0 = target;
            }
        }
    }
}

fn sync_transforms(mut players: Query<(&Position, &mut Transform), With<Player>>) {
    for (position, mut transform) in &mut players {
        transform.translation = position.0.extend(y_sorted_z(position.0.y));
    }
}

fn animate_players(
    time: Res<Time>,
    mut players: Query<(&PlayerInput, &mut AnimationPlayer, &mut Sprite), With<Player>>,
) {
    for (input, mut player, mut sprite) in &mut players {
        let animation = if input.direction == Vec2::ZERO {
            IDLE
        } else {
            RUN
        };
        if input.direction.x != 0. {
            sprite.flip_x = input.direction.x < 0.;
        }

        let Some(atlas) = &mut sprite.texture_atlas else {
            continue;
        };
        if player.animation != animation {
            *player = AnimationPlayer::new(animation);
            atlas.index = animation.first;
        } else if player.timer.tick(time.delta()).just_finished() {
            atlas.index = animation.first + (atlas.index - animation.first + 1) % animation.frames;
        }
    }
}
