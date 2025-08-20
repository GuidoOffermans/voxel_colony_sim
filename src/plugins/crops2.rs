// use crate::MyStates;
// use bevy::prelude::*;
// use bevy_asset_loader::prelude::*;
// use bevy_common_assets::json::JsonAssetPlugin;
// use serde::Deserialize;
// 
// pub(crate) fn plugin(app: &mut App) {
//     app.add_plugins((JsonAssetPlugin::<CropData>::new(&["json"])));
//     app.configure_loading_state(
//         LoadingStateConfig::new(MyStates::AssetLoading).load_collection::<PlayerAssets>(),
//     );
// }
// 
// #[derive(Debug, Clone, serde::Serialize, Deserialize, Asset, TypePath)]
// pub struct CropData {
//     pub name: String,
//     // pub sprite_path: String,
//     // pub growth_time: f32,
//     // pub growth_stages: u8,
//     // pub harvest_yield: RangeInclusive<u32>,
//     // pub sell_price: u32,
//     // pub water_needed: f32,
//     // // pub season: Vec<Season>,
//     // pub description: String,
// }
// 
// #[derive(AssetCollection, Resource)]
// struct PlayerAssets {
//     #[asset(path = "entities/crops")]
//     crop_data: Handle<CropData>,
// }
// #[derive(Component)]
// struct Crop {
//     harvestable: bool,
//     stage: u32,
// }
// 
// fn load_data(// entity_assets: Res<EntityAssets>,
//     // entity_configs: Res<Assets<EntityConfig>>,
// ) {
//     // info!("Loaded {} entity configs", entity_assets.configs.len());
// 
//     // Log each handle and its data
//     // entity_assets
//     //     .configs
//     //     .iter()
//     //     .enumerate()
//     //     .for_each(|(i, handle)| {
//     //         info!("Config {}: Handle ID = {:?}", i, handle.id());
//     //
//     //         // Use entity_configs.get(handle) instead of entity_assets.get(handle)
//     //         if let Some(config) = entity_configs.get(handle) {
//     //             info!("  - Positions: {:?}", config.positions);
//     //         } else {
//     //             warn!("  - Config data not yet loaded");
//     //         }
//     //     });
// }
// 
// // #[derive(serde::Deserialize, bevy::asset::Asset, bevy::reflect::TypePath)]
// // struct EntityConfig {
// //     positions: Vec<[f32; 3]>,
// // }
// //
// // #[derive(AssetCollection, Resource)]
// // pub struct EntityAssets {
// //     #[asset(path = "entities", collection(typed))]
// //     pub crops: Vec<Handle<EntityConfig>>,
// //     // // every .qb voxel mesh under the same tree -> QbMesh
// //     // #[asset(path = "entities", collection(typed))]
// //     // pub meshes:  Vec<Handle<QbMesh>>,
// // }
