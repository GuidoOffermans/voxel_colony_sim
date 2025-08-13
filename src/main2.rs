use bevy::diagnostic::DiagnosticsPlugin;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::window::PresentMode;
use clap::{Parser, Subcommand};
use core::time::Duration;
use lightyear::connection::server::Start;
use lightyear::netcode::NetcodeClient;
use lightyear::prelude::client::ClientPlugins;
use lightyear::prelude::server::ServerPlugins;

use crate::client_config::{ClientTransports, ExampleClient};
use crate::protocol::ProtocolPlugin;
use crate::server_config::{ExampleServer, ServerTransports};

mod client;
mod client_config;
mod server;
mod server_config;
mod shared;
mod protocol;

use crate::shared::{AUTH_BACKEND_ADDRESS, CLIENT_PORT, FIXED_TIMESTEP_HZ, SERVER_ADDR, SERVER_PORT, SHARED_SETTINGS};

/// CLI options to create an [`App`]
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub mode: Mode,
}

#[derive(Subcommand, Debug)]
pub enum Mode {
    Client {
        #[arg(short, long, default_value = None)]
        client_id: Option<u64>,
    },
    Server,
    None,
}

fn main() {
    let cli = Cli::parse();
    let mut app = App::new();

    match cli.mode {
        Mode::Client { client_id } => {
            app.add_plugins(
                DefaultPlugins
                    .build()
                    .set(WindowPlugin {
                        primary_window: Some(Window {
                            title: format!("Client: {}", env!("CARGO_PKG_NAME")),
                            resolution: (1024., 768.).into(),
                            present_mode: PresentMode::AutoVsync,
                            prevent_default_event_handling: true,
                            ..Default::default()
                        }),
                        ..default()
                    })
                    .set(log_plugin()),
            );
            app.add_plugins(ClientPlugins {
                tick_duration: Duration::from_secs_f64(1.0 / FIXED_TIMESTEP_HZ),
            });
            app.add_plugins(bevy_inspector_egui::bevy_egui::EguiPlugin::default());
            app.add_plugins(bevy_inspector_egui::quick::WorldInspectorPlugin::new());

            app.add_plugins(client::ExampleClientPlugin {
                auth_backend_address: AUTH_BACKEND_ADDRESS,
            });
            app.add_plugins(ProtocolPlugin);
            let client = app
                .world_mut()
                .spawn(ExampleClient {
                    client_id: client_id.unwrap_or(0),
                    client_port: CLIENT_PORT,
                    server_addr: SERVER_ADDR,
                    conditioner: None,
                    transport: ClientTransports::Udp,
                    shared: SHARED_SETTINGS,
                })
                .id();

            assert!(
                app.world().get::<NetcodeClient>(client).is_some(),
                "The example only works with netcode enabled!"
            );
            // remove the NetcodeClient for the example, as we want to show how we can
            // send the ConnectToken from the server to the client to build a NetcodeClient
            app.world_mut().entity_mut(client).remove::<NetcodeClient>();

        }
        Mode::Server => {
            app.add_plugins((MinimalPlugins, log_plugin(), StatesPlugin, DiagnosticsPlugin));
            app.add_plugins(ServerPlugins {
                tick_duration: Duration::from_secs_f64(1.0 / FIXED_TIMESTEP_HZ),
            });
            // NOTE: the ProtocolPlugin must be added AFTER the Client/Server plugins
            // app.add_plugins(SharedPlugin);
            app.add_plugins(server::ExampleServerPlugin {
                game_server_addr: SERVER_ADDR,
                auth_backend_addr: AUTH_BACKEND_ADDRESS,
            });
            app.add_plugins(ProtocolPlugin);
            let server = app
                .world_mut()
                .spawn(ExampleServer {
                    conditioner: None,
                    transport: ServerTransports::Udp { local_port: SERVER_PORT },
                    shared: SHARED_SETTINGS,
                })
                .id();
            app.world_mut().trigger_targets(Start, server);
        }
        Mode::None => {
            panic!("Mode is required");
        }
    }
    app.run();
}

pub fn log_plugin() -> LogPlugin {
    LogPlugin {
        level: Level::INFO,
        filter: "wgpu=error,bevy_render=info,bevy_ecs=warn,bevy_time=warn".to_string(),
        ..default()
    }
}
