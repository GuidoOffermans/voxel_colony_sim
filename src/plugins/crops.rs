use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_common_assets::json::JsonAssetPlugin;
use serde::Deserialize;
use std::time::Duration;
use bevy::{input::mouse::MouseButtonInput, prelude::*, render::camera::*};

use crate::plugins::game_clock::GameClock;
use crate::plugins::growing::{Growable, GrowthPhase};
use crate::{GameStates, VoxModel};

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins(JsonAssetPlugin::<CropData>::new(&["json"]));
    app.configure_loading_state(
        LoadingStateConfig::new(GameStates::AssetLoading)
            .load_collection::<CropDataAssets>()
            .load_collection::<VoxelModels>(),
    );
    app.add_systems(
        OnEnter(GameStates::Running),
        (test_vox_model, spawn_initial_crops),
    );
}

#[derive(AssetCollection, Resource)]
pub(crate) struct CropDataAssets {
    #[asset(path = "entities/test.json")]
    pub(crate) crop_data: Handle<CropData>,
}

#[derive(AssetCollection, Resource)]
pub(crate) struct VoxelModels {
    #[asset(key = "folder_typed", collection(typed, mapped))]
    pub(crate) scenes: HashMap<String, Handle<Scene>>,
}

#[derive(Debug, Clone, Deserialize, Asset, TypePath)]
pub struct CropData {
    pub name: String,
    pub growth_duration: f32,
    pub phases: Vec<CropPhaseData>,
}

#[derive(Debug, Clone, Component, Deserialize, Default)]
pub struct CropPhaseData {
    pub model: String,
    pub description: String,
    pub name: String,
}

#[derive(Component, Deserialize, Default)]
pub struct Crop {
    pub name: String,
    pub growth: f32,
    pub growth_rate: f32,
    pub current_phase: u8,
    pub progress: f32,
}

fn spawn_initial_crops(
    mut commands: Commands,
    game_clock: Res<GameClock>,
    crops_assets: Res<CropDataAssets>,
    crop_datas: Res<Assets<CropData>>,
    asset_server: Res<AssetServer>,
) {
    let crop = crop_datas.get(&crops_assets.crop_data).unwrap();
    commands.spawn((
        Transform::from_xyz(2.0, 0.0, 2.0).with_scale(Vec3::splat(0.1)),
        Crop {
            growth: 0.0,
            name: crop.name.clone(),
            growth_rate: crop.growth_duration, // per hour
            current_phase: 0,
            progress: 0.0,
        },
        Growable {
            last_growth_tick: game_clock.total_ticks(),
            base_growth_rate: 15.0,
            progress: 0.0,
            current_stage: 0,
            growth_stages: crop
                .phases
                .iter()
                .map(|p| GrowthPhase {
                    name: p.name.clone(),
                    description: p.description.clone(),
                    model_path: p.model.clone(),
                })
                .collect(),
        },
        SceneRoot(asset_server.load(crop.phases.first().unwrap().model.as_str())),
    ));

    info!("Initial crops spawned.");
}

fn test_vox_model(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        SceneRoot(asset_server.load("corn_1.vox")),
        VoxModel,
        Transform::from_xyz(-1.0, 0.0, 0.0).with_scale(Vec3::splat(0.1)),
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



