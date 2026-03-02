use avian2d::prelude::*;
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;

mod components;
mod inputs;
mod systems;

use components::*;
use inputs::*;
use systems::*;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            EnhancedInputPlugin,
            PhysicsPlugins::default(),
            PhysicsDebugPlugin,
        ))
        .insert_gizmo_config(
            PhysicsGizmos {
                collider_color: Some(Color::linear_rgb(0.0, 1.0, 0.0)),
                ..default()
            },
            GizmoConfig::default(),
        )
        .add_plugins(systems::Systems)
        .run();
}
