use bevy::{
    color::palettes::basic::{BLUE, RED},
    prelude::*,
};

use super::{
    player::{Player, Position, PLAYER_RADIUS},
    weapon::Weapon,
    SimulationSet,
};
use crate::GameState;

/// Whether the player, or its weapon, is touching another player or weapon.
#[derive(Component, Debug, Default)]
pub struct Colliding(pub bool);

/// Whether the hitboxes are drawn. F1 toggles it.
#[derive(Resource)]
struct ShowHitboxes(bool);

type Circle = (Vec2, f32);

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ShowHitboxes(true))
            .add_systems(
                FixedUpdate,
                detect_collisions.in_set(SimulationSet::Collision),
            )
            .add_systems(
                Update,
                (toggle_hitboxes, draw_hitboxes).run_if(in_state(GameState::InGame)),
            );
    }
}

/// The circles that make up a player: its body and its weapon.
fn hitboxes(position: &Position, weapon: &Weapon) -> [Circle; 2] {
    [
        (position.0, PLAYER_RADIUS),
        (weapon.hitbox_center(position.0), Weapon::HITBOX_RADIUS),
    ]
}

fn overlap(a: &[Circle], b: &[Circle]) -> bool {
    a.iter().any(|(center_a, radius_a)| {
        b.iter().any(|(center_b, radius_b)| {
            center_a.distance_squared(*center_b) < (radius_a + radius_b).powi(2)
        })
    })
}

// TODO: use spatial partitioning once there are enough players to need it
// (this compares every pair).
fn detect_collisions(mut players: Query<(&Position, &mut Weapon, &mut Colliding), With<Player>>) {
    let shapes: Vec<_> = players
        .iter()
        .map(|(position, weapon, _)| hitboxes(position, weapon))
        .collect();

    for (i, (_, mut weapon, mut colliding)) in players.iter_mut().enumerate() {
        let touching = shapes
            .iter()
            .enumerate()
            .any(|(j, other)| i != j && overlap(&shapes[i], other));

        // The weapon bounces back the moment the contact starts.
        if touching && !colliding.0 {
            weapon.reverse_rotation();
        }
        colliding.0 = touching;
    }
}

fn toggle_hitboxes(keys: Res<ButtonInput<KeyCode>>, mut show: ResMut<ShowHitboxes>) {
    if keys.just_pressed(KeyCode::F1) {
        show.0 = !show.0;
    }
}

fn draw_hitboxes(
    show: Res<ShowHitboxes>,
    players: Query<(&Position, &Weapon, &Colliding), With<Player>>,
    mut gizmos: Gizmos,
) {
    if !show.0 {
        return;
    }
    for (position, weapon, colliding) in &players {
        let color = if colliding.0 { BLUE } else { RED };
        for (center, radius) in hitboxes(position, weapon) {
            gizmos.circle_2d(Isometry2d::from_translation(center), radius, color);
        }
    }
}
