use bevy::prelude::*;

mod plugins;

mod prelude {
    pub use super::*;
}

pub mod client;
pub mod server;
pub mod shared;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(plugins::camera::plugin);
    }
}

