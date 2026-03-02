use crate::inputs::*;
use avian2d::prelude::*;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

use crate::components::*;

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn((
        Player,
        actions!(Player[(Action::<Movement>::new(), Bindings::spawn(Cardinal::wasd_keys()),),]),
        Sprite::from_image(assets.load("img/v1.png")),
        Transform::from_xyz(0.0, 0.0, 0.0),
        RigidBody::Kinematic,
        Collider::rectangle(200.0, 200.0),
        Health(10),
        Speed(1000.0),
        LinearVelocity(Vec2::ZERO),
    ));

    commands.spawn((
        Sprite::from_image(assets.load("img/v1.png")),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::ONE * 0.5),
    ));
}

pub struct Systems;
impl Plugin for Systems {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}
