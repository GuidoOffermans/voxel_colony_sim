use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy_replicon::prelude::*;
use bevy_replicon_renet2::RepliconRenetPlugins;
use clap::Parser;
use std::net::{IpAddr, Ipv4Addr};
use voxel_colony_sim::client::SimpleClientPlugin;
use voxel_colony_sim::server::SimpleServerPlugin;
use voxel_colony_sim::shared::{ClientConfig, ServerConfig};
use voxel_colony_sim::AppPlugin;

const WINDOW_SCALE: f32 = 1.3;
const PORT: u16 = 5000;

/// A simple game with moving boxes.
#[derive(Parser, PartialEq, Resource)]
enum Cli {
    /// No networking will be used, the player will control its box locally.
    SinglePlayer,
    /// Run game instance will act as both a player and a host.
    Server {
        #[arg(short, long, default_value_t = PORT)]
        port: u16,
    },
    /// The game instance will connect to a host in order to start the game.
    Client {
        #[arg(short, long, default_value_t = Ipv4Addr::LOCALHOST.into())]
        ip: IpAddr,

        #[arg(short, long, default_value_t = PORT)]
        port: u16,
    },
}

impl Default for Cli {
    fn default() -> Self {
        Self::parse()
    }
}

fn main() {
    let cli = Cli::parse();

    let mut app = App::new();

    match cli {
        Cli::Server { port } => {
            app.insert_resource(ServerConfig { port });
            app.add_plugins((
                MinimalPlugins,
                StatesPlugin,
                AssetPlugin::default(),
                LogPlugin::default(),
                RepliconPlugins
                    .build()
                    .disable::<ClientPlugin>()
                    .set(ServerPlugin {
                        ..Default::default()
                    }),
                RepliconRenetPlugins,
            ));
            app.add_plugins(SimpleServerPlugin);
        }
        Cli::Client { ip, port } => {
            app.insert_resource(ClientConfig { port, ip });
            app.add_plugins((
                DefaultPlugins.set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Replicon Example Client".to_string(),
                        resolution: (1280.0 * WINDOW_SCALE, 720.0 * WINDOW_SCALE).into(),
                        position: WindowPosition::At(IVec2::new(1750, 1)),
                        focused: false,
                        ..default()
                    }),
                    ..default()
                }),
                RepliconPlugins,
                RepliconRenetPlugins,
            ));
            app.add_plugins(SimpleClientPlugin);
            app.add_plugins(AppPlugin);
        }
        Cli::SinglePlayer => {
            log::info!("starting single-player game");
        }
    }
    app.run();
}
