use bevy::prelude::*;
use bevy_asset_loader::prelude::{LoadingState, LoadingStateAppExt};
use plugins::world::MyMainWorld;

mod plugins;

mod prelude {
    pub use super::*;
}

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(plugins::default::plugin);
        app.add_plugins(plugins::debug::plugin);
        app.add_plugins(plugins::camera::plugin);
        app.add_plugins(plugins::world::plugin);
        app.add_plugins(plugins::growing::plugin);
        app.add_plugins(plugins::villager::plugin);
        app.init_state::<MyStates>();
        app.add_loading_state(
            LoadingState::new(MyStates::AssetLoading).continue_to_state(MyStates::Next), // .load_collection::<EntityAssets>(),
        );
    }
}

#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum MyStates {
    #[default]
    AssetLoading,
    Next,
}
