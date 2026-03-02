use bevy::prelude::*;

mod player;
mod setup;

use player::*;
use setup::*;

pub struct Systems;
impl Plugin for Systems {
    fn build(&self, app: &mut App) {
        app.add_plugins((setup::Systems, player::Systems));
    }
}
