use std::{
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    time::SystemTime,
};

use bevy::app::{App, Plugin, Startup, Update};
use bevy::prelude::{Commands, OnAdd, Query, Res, Time, Transform, Trigger};
use bevy_asset_loader::loading_state::{LoadingState, LoadingStateAppExt};
use bevy_renet2::netcode::{
    NativeSocket, NetcodeServerTransport, ServerAuthentication, ServerSetupConfig,
};
use bevy_renet2::prelude::{ConnectionConfig, RenetServer};
use bevy_replicon::prelude::{ConnectedClient, RepliconChannels};
use bevy_replicon_renet2::RenetChannelsExt;
use crate::plugins::simulation::SimulationPlugin;
use crate::plugins::crops::crops_server::CropsServerPlugin;
use crate::prelude::{AppExtStates, Fixed, States};
use crate::shared::{ServerConfig, SharedPlugin};

#[derive(Clone, Eq, PartialEq, Debug, Hash, Default, States)]
pub enum ServerStates {
    #[default]
    DataLoading,
    Running,
}

pub struct SimpleServerPlugin;

impl Plugin for SimpleServerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(20.0));
        app.init_state::<ServerStates>();
        app.add_loading_state(
            LoadingState::new(ServerStates::DataLoading).continue_to_state(ServerStates::Running),
        );
        app.add_plugins(SharedPlugin);
        app.add_plugins(SimulationPlugin);
        app.add_plugins(CropsServerPlugin);
        app.add_systems(Startup, server_startup);
        app.add_observer(spawn_clients);
    }
}

fn server_startup(
    mut commands: Commands,
    channels: Res<RepliconChannels>,
    config: Res<ServerConfig>,
) {
    const PROTOCOL_ID: u64 = 0x8f9a_d2c3_b147_55e1;

    let port = config.port;

    let server = RenetServer::new(ConnectionConfig::from_channels(
        channels.server_configs(),
        channels.client_configs(),
    ));

    let current_time = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();

    // let public_addr = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), port);
    // let socket = UdpSocket::bind(public_addr).unwrap();
    let public_addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port)); // or UNSPECIFIED for LAN
    let socket = UdpSocket::bind(public_addr).unwrap();

    let server_config = ServerSetupConfig {
        current_time,
        max_clients: 10,
        protocol_id: PROTOCOL_ID,
        authentication: ServerAuthentication::Unsecure,
        socket_addresses: vec![vec![public_addr]],
    };
    let transport =
        NetcodeServerTransport::new(server_config, NativeSocket::new(socket).unwrap()).unwrap();

    commands.insert_resource(server);
    commands.insert_resource(transport);

    // commands.spawn((Transform::from_xyz(0.0, 0.5, 1.0), PlayerBox::default()));

    log::info!("starting server at port {port}");
}

/// Spawns a new box whenever a client connects.
fn spawn_clients(trigger: Trigger<OnAdd, ConnectedClient>, mut commands: Commands) {
    // Hash index to generate visually distinctive color.
}

// /// Despawns a box whenever a client disconnects.
// fn despawn_clients(
//     trigger: Trigger<OnRemove, ConnectedClient>,
//     mut commands: Commands,
//     boxes: Query<(Entity, &BoxOwner)>,
// ) {
//     let (entity, _) = boxes
//         .iter()
//         .find(|(_, owner)| owner.0 == trigger.target())
//         .expect("all clients should have entities");
//     commands.entity(entity).despawn();
// }
