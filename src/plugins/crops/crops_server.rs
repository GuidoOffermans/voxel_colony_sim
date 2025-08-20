use std::time::Duration;
use bevy::prelude::*;
use bevy_asset_loader::asset_collection::AssetCollection;
use bevy_asset_loader::loading_state::LoadingStateAppExt;
use bevy_asset_loader::prelude::{ConfigureLoadingState, LoadingStateConfig};
use bevy_common_assets::json::JsonAssetPlugin;
use serde::Deserialize;

use crate::plugins::crops::{Crop, CropPhase, CropsPlugin};
use crate::server::ServerStates;

pub struct CropsServerPlugin;

impl Plugin for CropsServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(CropsPlugin);
        app.add_plugins(JsonAssetPlugin::<CropData>::new(&["json"]));
        app.configure_loading_state(
            LoadingStateConfig::new(ServerStates::DataLoading).load_collection::<CropDataAssets>(),
        );
        app.add_systems(OnEnter(ServerStates::Running), spawn_initial_crops);
        app.add_systems(
            FixedUpdate,
            grow_crops.run_if(in_state(ServerStates::Running)),
        );
    }
}

#[derive(Debug, Clone, serde::Serialize, Deserialize, Asset, TypePath)]
pub struct CropData {
    pub name: String,
    pub growth_rate: f32,
    pub phases: Vec<CropPhase>,
}

#[derive(AssetCollection, Resource)]
struct CropDataAssets {
    #[asset(path = "entities/test.json")]
    crop_data: Handle<CropData>,
}

fn spawn_initial_crops(
    mut commands: Commands,
    crops_assets: Res<CropDataAssets>,
    crop_datas: Res<Assets<CropData>>,
) {
    let crop = crop_datas.get(&crops_assets.crop_data).unwrap();
    commands.spawn((
        Transform::from_xyz(2.0, 0.0, 2.0).with_scale(Vec3::splat(0.1)),
        Crop {
            growth: 0.0,
            name: crop.name.clone(),
            growth_rate: crop.growth_rate,
            phases: crop.phases.clone(),
            current_phase: 0,
        },
        GrowthTimer(Timer::new(Duration::from_secs(10), TimerMode::Repeating)),

    ));
    info!("Initial crops spawned.");

    info!("{}", crop.name);
}

#[derive(Component, Deref, DerefMut)]
struct GrowthTimer(Timer);

fn grow_crops(time: Res<Time>, mut crops: Query<(&mut Crop, &mut GrowthTimer)>) {

    for (mut crop, mut timer) in &mut crops {
        if crop.phases.is_empty() {
            continue;
        }

        crop.growth = (crop.growth + time.delta_secs()).min(1.0);

        // tick phase timer; advance when it fires
        if timer.tick(time.delta()).just_finished() {
            let last_idx = crop.phases.len().saturating_sub(1) as u8;
            if crop.current_phase < last_idx {
                crop.current_phase += 1;
            }
            // if you want it to stop advancing at the last phase:
            if crop.current_phase >= last_idx {
                // optional: stop the timer
                timer.pause();
            }
        }
    }

    // for mut crop in crops.iter_mut() {
    //     if crop.phases.is_empty() {
    //         continue; // No phases defined, skip this crop.
    //     }
    //     if crop.growth <= 0.0 {
    //         // set next phase
    //         crop.current_phase = (crop.current_phase + 1) % crop.phases.len() as u8;
    //     }
    //     if crop.growth >= 1.0 {
    //         continue; // Crop is already fully grown, skip further processing.
    //     }
    //     crop.growth += time.delta_secs() * GROW_SPEED;
    //
    // }
}
