use avian2d::prelude::*;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

use crate::components::*;
use crate::inputs::*;

fn movement(
    movement: Single<&Action<Movement>>,
    mut plr: Single<(&mut LinearVelocity, &Speed), With<Player>>,
) {
    let plr_speed = plr.1.0;

    **plr.0 = movement.normalize_or_zero() * plr_speed;
}

fn camera(
    mut camera_trans: Single<&mut Transform, With<Camera2d>>,
    player_trans: Single<&Transform, (With<Player>, Without<Camera2d>)>,
) {
    camera_trans.translation = player_trans.translation;
}

pub struct Systems;
impl Plugin for Systems {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, camera)
            .add_input_context::<Player>()
            .add_systems(Update, movement);
    }
}
