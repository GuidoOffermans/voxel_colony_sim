use crate::client::{ClientAssets, GameStates, VoxModel};
use crate::plugins::crops::{Crop, CropsPlugin};
use bevy::prelude::*;

pub struct CropsClientPlugin;

impl Plugin for CropsClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(CropsPlugin);
        app.add_systems(OnEnter(GameStates::GamePlay), test_vox_model);
        app.add_systems(
            FixedUpdate,
            (render_crops2).run_if(in_state(GameStates::GamePlay)),
        );
    }
}

fn test_vox_model(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        SceneRoot(asset_server.load("corn_1.vox")),
        Transform::from_xyz(-1.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
    commands.spawn((
        SceneRoot(asset_server.load("corn_2.vox")),
        Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
    commands.spawn((
        SceneRoot(asset_server.load("corn_3.vox")),
        Transform::from_xyz(1.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
    commands.spawn((
        SceneRoot(asset_server.load("corn_4.vox")),
        Transform::from_xyz(2.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
    commands.spawn((
        SceneRoot(asset_server.load("corn_5.vox")),
        Transform::from_xyz(3.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
    commands.spawn((
        SceneRoot(asset_server.load("corn_12.vox")),
        Transform::from_xyz(4.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
        VoxModel,
    ));
}

fn render_crops2(
    mut commands: Commands,
    crops: Query<(Entity, &Crop), Changed<Crop>>,
    assets: Res<ClientAssets>,
) {
    for (e, crop) in crops.iter() {
        if let Some(handle) = assets.scenes.get(&crop.phases[crop.current_phase as usize].model) {
            commands.entity(e).insert((
                SceneRoot(handle.clone()),
                VoxModel,
            ));
        }

    }
}
