use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{map::TILE_SIZE, player::PlayerInput, SimulationSet};
use crate::GameState;

/// The sword that keeps spinning around its player.
#[derive(Component, Debug)]
pub struct Weapon {
    /// Direction of the blade, in radians, counter-clockwise from the x axis.
    pub angle: f32,
    /// Radians per simulation tick. Negative is clockwise.
    pub rotation_speed: f32,
}

impl Weapon {
    /// The sword texture is 16x32 and is drawn at 1.5 times its size.
    pub const SPRITE_SIZE: Vec2 = Vec2::new(24., 48.);
    pub const HITBOX_RADIUS: f32 = TILE_SIZE / 2.;
    /// Distance of the hitbox centre from the player.
    const HITBOX_OFFSET: f32 = TILE_SIZE / 2.;

    pub fn new(rotation_speed: f32) -> Self {
        Self {
            angle: 0.,
            rotation_speed,
        }
    }

    pub fn reverse_rotation(&mut self) {
        self.rotation_speed = -self.rotation_speed;
    }

    /// Centre of the hitbox of a weapon held by a player at `player_position`.
    pub fn hitbox_center(&self, player_position: Vec2) -> Vec2 {
        player_position + Vec2::from_angle(self.angle) * Self::HITBOX_OFFSET
    }
}

/// The sword image, a child of the player that holds the [`Weapon`].
#[derive(Component)]
pub struct WeaponSprite;

pub struct WeaponPlugin;

impl Plugin for WeaponPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, rotate_weapons.in_set(SimulationSet::Movement))
            .add_systems(
                Update,
                sync_weapon_sprites.run_if(in_state(GameState::InGame)),
            );
    }
}

fn rotate_weapons(mut weapons: Query<(&mut Weapon, &mut PlayerInput)>) {
    for (mut weapon, mut input) in &mut weapons {
        if std::mem::take(&mut input.flip_weapon) {
            weapon.reverse_rotation();
        }
        weapon.angle += weapon.rotation_speed;
    }
}

fn sync_weapon_sprites(
    weapons: Query<&Weapon>,
    mut sprites: Query<(&ChildOf, &mut Transform), With<WeaponSprite>>,
) {
    for (child_of, mut transform) in &mut sprites {
        if let Ok(weapon) = weapons.get(child_of.parent()) {
            // The blade points up in the image, so angle 0 needs a quarter turn.
            transform.rotation = Quat::from_rotation_z(weapon.angle - FRAC_PI_2);
        }
    }
}
