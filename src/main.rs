use bevy::prelude::*;

mod components;
mod systems;

use components::*;
use systems::*;

fn main() {
    App::new()
        //.add_systems()
        .add_plugins(systems::Systems)
        .run();
}
