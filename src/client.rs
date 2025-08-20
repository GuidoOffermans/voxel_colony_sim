use crate::plugins::crops::crops_client::CropsClientPlugin;
use crate::server::ServerStates;
use crate::shared::{ClientConfig, SharedPlugin};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy_asset_loader::prelude::*;
use bevy_renet2::netcode::{ClientAuthentication, NativeSocket, NetcodeClientTransport};
use bevy_renet2::prelude::{ConnectionConfig, RenetClient};
use bevy_replicon::prelude::{Channel, ClientTriggerAppExt, ClientTriggerExt, RepliconChannels};
use bevy_replicon_renet2::RenetChannelsExt;
use bevy_vox::VoxPlugin;
use bevy_voxel_world::prelude::{DefaultWorld, VoxelWorld, VoxelWorldPlugin, WorldVoxel};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::SystemTime;

#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum GameStates {
    #[default]
    AssetLoading,
    GamePlay,
}

#[derive(Component)]
pub struct VoxModel;

pub struct SimpleClientPlugin;

impl Plugin for SimpleClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameStates>();
        app.add_loading_state(
            LoadingState::new(GameStates::AssetLoading)
                .continue_to_state(GameStates::GamePlay)
                .with_dynamic_assets_file::<StandardDynamicAssetCollection>(
                    "full_dynamic_collection.assets.ron",
                )
                .load_collection::<ClientAssets>(),
        );
        app.add_plugins(SharedPlugin);
        app.add_plugins(CropsClientPlugin);
        app.add_plugins(VoxPlugin { swap_yz: true });
        app.add_plugins(VoxelWorldPlugin::<DefaultWorld>::default());
        app.add_systems(
            OnEnter(GameStates::GamePlay),
            (client_startup, spawn_light, create_voxel_scene),
        );
    }
}



#[derive(AssetCollection, Resource)]
pub(crate) struct ClientAssets {
    #[asset(key = "folder_typed", collection(typed, mapped))]
    pub(crate) scenes: HashMap<String, Handle<Scene>>,
}

pub fn create_voxel_scene(mut voxel_world: VoxelWorld<DefaultWorld>) {
    for x in -30..30 {
        for z in -30..30 {
            voxel_world.set_voxel(IVec3::new(x, -1, z), WorldVoxel::Solid(0));
        }
    }
}

fn client_startup(
    mut commands: Commands,
    channels: Res<RepliconChannels>,
    config: Res<ClientConfig>,
) {
    let port = config.port;
    let ip = config.ip;
    log::info!("connecting to {ip}:{port}");
    let client = RenetClient::new(
        ConnectionConfig::from_channels(channels.server_configs(), channels.client_configs()),
        false,
    );

    let current_time = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    // let client_id = current_time.as_millis() as u64;
    let client_id = 1755542;
    let server_addr = SocketAddr::new(ip, port);
    // let socket = UdpSocket::bind((ip, 0)).unwrap();
    let socket = UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))).unwrap();
    const PROTOCOL_ID: u64 = 0x8f9a_d2c3_b147_55e1;
    let authentication = ClientAuthentication::Unsecure {
        client_id,
        protocol_id: PROTOCOL_ID,
        socket_id: 0,
        server_addr,
        user_data: None,
    };
    let transport = NetcodeClientTransport::new(
        current_time,
        authentication,
        NativeSocket::new(socket).unwrap(),
    )
    .unwrap();

    commands.insert_resource(client);
    commands.insert_resource(transport);

    commands.spawn((
        Text(format!("Client: {client_id}")),
        TextFont {
            font_size: 30.0,
            ..default()
        },
        TextColor::WHITE,
    ));
}

fn spawn_light(mut commands: Commands) {
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    commands.spawn((
        PointLight {
            intensity: 3_000_000.0,
            ..Default::default()
        },
        Transform::from_xyz(3.0, 7.5, 4.5),
    ));
}
