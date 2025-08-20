// use crate::prelude::{
//     in_state, App, Assets, Bundle, Color, Commands, Component, Cuboid, Fixed,
//     FixedUpdate, IntoScheduleConfigs, Mesh, Mesh3d, MeshMaterial3d, OnEnter, Query, Res,
//     ResMut, StandardMaterial, Time, Transform,
// };
// use crate::MyStates;
// 
// pub(crate) fn plugin(app: &mut App) {
//     app.add_systems(OnEnter(MyStates::Next), spawn_villager);
//     app.add_systems(FixedUpdate, move_villager.run_if(in_state(MyStates::Next)));
// }
// 
// #[derive(Component)]
// struct Xp(u32);
// 
// #[derive(Component)]
// struct Health {
//     current: u32,
//     max: u32,
// }
// 
// #[derive(Component)]
// struct Villager;
// 
// #[derive(Bundle)]
// struct VillagerBundle {
//     marker: Villager,
//     health: Health,
//     xp: Xp,
// }
// 
// fn spawn_villager(
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<StandardMaterial>>,
// ) {
//     commands.spawn((
//         Mesh3d(meshes.add(Cuboid::new(1.0, 2.0, 1.0))),
//         MeshMaterial3d(materials.add(Color::srgb_u8(255, 200, 150))),
//         Transform::from_xyz(0.0, 1.0, 0.0),
//         VillagerBundle {
//             marker: Villager,
//             health: Health {
//                 current: 100,
//                 max: 100,
//             },
//             xp: Xp(0),
//         },
//     ));
// }
// 
// fn move_villager(mut query: Query<(&mut Transform, &Villager)>, time_fixed: Res<Time<Fixed>>) {
//     for (mut transform, _) in query.iter_mut() {
//         // Simple movement logic for the villager
//         transform.translation.x += time_fixed.delta_secs() * 0.5;
//         if transform.translation.x > 10.0 {
//             transform.translation.x = -10.0;
//         }
//     }
// }
