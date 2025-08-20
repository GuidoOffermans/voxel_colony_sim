// use bevy::prelude::*;
// use crate::MyStates;
// use bevy::asset::Asset;
// use bevy::math::IVec3;
// use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
// use bevy::prelude::{Resource, TypePath};
// use bevy::render::mesh::MeshVertexBufferLayoutRef;
// use bevy::render::render_resource::{
//     AsBindGroup, RenderPipelineDescriptor, ShaderDefVal, ShaderRef, SpecializedMeshPipelineError,
// };
// use bevy_voxel_world::prelude::{VoxelWorld, VoxelWorldConfig, WorldVoxel};
// use bevy_voxel_world::rendering::{vertex_layout, VOXEL_TEXTURE_SHADER_HANDLE};
// use std::sync::Arc;
// use bevy::app::App;
//
// const RED: u8 = 0;
// const GREEN: u8 = 1;
// const BLUE: u8 = 2;
//
// pub(crate) fn plugin(app: &mut App) {
//     app.add_plugins(MaterialPlugin::<CustomVoxelMaterial>::default());
//     app.add_plugins(
//         bevy_voxel_world::prelude::VoxelWorldPlugin::with_config(MyMainWorld)
//             .with_material(CustomVoxelMaterial { _unused: 0 }),
//     );
//     app.add_systems(OnEnter(MyStates::Next), (setup, create_voxel_scene));
// }
//
// #[derive(Resource, Clone, Default)]
// pub struct MyMainWorld;
//
// impl VoxelWorldConfig for MyMainWorld {
//     type MaterialIndex = u8;
//     type ChunkUserBundle = ();
//
//     fn texture_index_mapper(&self) -> Arc<dyn Fn(Self::MaterialIndex) -> [u32; 3] + Send + Sync> {
//         Arc::new(|vox_mat: u8| match vox_mat {
//             RED => [1, 1, 1],
//             GREEN => [2, 2, 2],
//             BLUE | _ => [3, 3, 3],
//         })
//     }
// }
//
// pub fn create_voxel_scene(mut voxel_world: VoxelWorld<MyMainWorld>) {
//     // 20 by 20 floor
//     for x in -30..30 {
//         for z in -30..30 {
//             voxel_world.set_voxel(IVec3::new(x, -1, z), WorldVoxel::Solid(BLUE));
//         }
//     }
//
//     // voxel_world.set_voxel(IVec3::new(0, 0, 0), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(1, 0, 0), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(0, 0, 1), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(0, 0, -1), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(-1, 0, 0), WorldVoxel::Solid(GREEN));
//     // voxel_world.set_voxel(IVec3::new(-2, 0, 0), WorldVoxel::Solid(GREEN));
//     // voxel_world.set_voxel(IVec3::new(-1, 1, 0), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(-2, 1, 0), WorldVoxel::Solid(RED));
//     // voxel_world.set_voxel(IVec3::new(0, 1, 0), WorldVoxel::Solid(RED));
// }
//
// #[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
// pub struct CustomVoxelMaterial {
//     pub _unused: u32,
// }
//
// impl Material for CustomVoxelMaterial {
//     fn vertex_shader() -> ShaderRef {
//         VOXEL_TEXTURE_SHADER_HANDLE.into()
//     }
//
//     fn fragment_shader() -> ShaderRef {
//         "custom_material.wgsl".into()
//     }
//
//     fn specialize(
//         _pipeline: &MaterialPipeline<Self>,
//         descriptor: &mut RenderPipelineDescriptor,
//         layout: &MeshVertexBufferLayoutRef,
//         _key: MaterialPipelineKey<Self>,
//     ) -> bevy::prelude::Result<(), SpecializedMeshPipelineError> {
//         // Skip specialization if this is the prepass pipeline
//         // This is necessary in some cases because the prepass pipeline expects a different vertex layout
//         if descriptor
//             .vertex
//             .shader_defs
//             .contains(&ShaderDefVal::Bool("PREPASS_PIPELINE".into(), true))
//         {
//             return Ok(());
//         }
//
//         // Use `vertex_layout()` from `bevy_voxel_world` to get the correct vertex layout
//         let vertex_layout = layout.0.get_layout(&vertex_layout())?;
//         descriptor.vertex.buffers = vec![vertex_layout];
//         Ok(())
//     }
// }
//
// fn setup(
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<StandardMaterial>>,
// ) {
//     commands.spawn((
//         Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
//         MeshMaterial3d(materials.add(Color::srgb_u8(124, 199, 255))),
//         Transform::from_xyz(10.0, 0.5, 10.0),
//     ));
//
//     commands.spawn((
//         PointLight {
//             shadows_enabled: true,
//             ..default()
//         },
//         Transform::from_xyz(4.0, 8.0, 4.0),
//     ));
// }
