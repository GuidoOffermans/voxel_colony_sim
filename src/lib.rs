use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_vox::VoxPlugin;

mod plugins;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(plugins::default::plugin);
        app.add_plugins(plugins::debug::plugin);
        app.init_state::<GameStates>();
        app.add_loading_state(
            LoadingState::new(GameStates::AssetLoading)
                .continue_to_state(GameStates::Running)
                .with_dynamic_assets_file::<StandardDynamicAssetCollection>(
                    "full_dynamic_collection.assets.ron",
                ),
        );
        app.add_plugins(VoxPlugin { swap_yz: true });
        app.add_plugins(plugins::camera::plugin);
        app.add_plugins(plugins::world::plugin);
        app.add_plugins(plugins::simulation::plugin);
        app.add_plugins(plugins::crops::plugin);
        app.add_plugins(plugins::game_clock::plugin);
        app.add_plugins(plugins::growing::plugin);
        // app.add_plugins(plugins::grid::plugin);
        app.add_plugins(plugins::farming::plugin);
        app.add_plugins(plugins::placement::plugin);
        // app.add_plugins(plugins::growing::plugin);
        // app.add_plugins(plugins::villager::plugin);
    }
}

#[derive(Component)]
pub struct VoxModel;

#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum GameStates {
    #[default]
    AssetLoading,
    Running,
}
