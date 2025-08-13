use async_compat::Compat;
use core::net::SocketAddr;

use crate::protocol::Character;
use bevy::prelude::*;
use bevy::tasks::futures_lite::future;
use bevy::tasks::{block_on, IoTaskPool, Task};
use lightyear::connection::client::ClientState;
use lightyear::netcode::{ConnectToken, CONNECT_TOKEN_BYTES};
use lightyear::prelude::client::*;
use lightyear::prelude::*;

pub struct ExampleClientPlugin {
    pub auth_backend_address: SocketAddr,
}

impl Plugin for ExampleClientPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ConnectTokenRequestTask {
            auth_backend_addr: self.auth_backend_address,
            task: None,
        });

        app.add_systems(Startup, spawn_connect_button);
        app.add_systems(Startup, init);
        app.add_systems(Update, fetch_connect_token);
        app.add_systems(Update, update_button_text);
        app.add_systems(Update, draw_boxes);
        app.add_observer(on_disconnect);
        app.add_observer(handle_connection);
        app.add_observer(handle_disconnection);
    }
}

pub(crate) fn draw_boxes(
    character_query: Query<&Character>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity) in character_query.iter() {
        info!(?entity, "Adding cosmetics to character {:?}", entity);
        // commands.entity(entity).insert((
        //     Transform::from_xyz(0.0, 0.5, 0.0),
        //     Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        //     MeshMaterial3d(materials.add(Color::srgb_u8(124, 255, 255))),
        // ));
    }
}

fn init(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // circular base
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(4.0))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    // cube
    // commands.spawn((
    //     Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
    //     MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
    //     Transform::from_xyz(0.0, 0.5, 0.0),
    // ));
    // light
    commands.spawn((
        PointLight {
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.5, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

// fn spawn_character(
//     trigger: Trigger<OnAdd, (Character, Confirmed)>,
//     mut commands: Commands,
//     mut meshes: ResMut<Assets<Mesh>>,
//     mut materials: ResMut<Assets<StandardMaterial>>,
// ) {
//     let entity = trigger.target();
//     commands.entity(entity).insert((
//         Name("Character".to_string()),
//         Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
//         MeshMaterial3d(materials.add(Color::srgb_u8(124, 255, 255))),
//     ));
// }

fn draw_character(
    query: Query<(&mut Transform, &Character)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for c in &query {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 2.0, 1.0))),
            MeshMaterial3d(materials.add(Color::srgb_u8(255, 200, 150))),
        ));
    }
    // commands.spawn((
    //     // Mesh3d(meshes.add(Cuboid::new(1.0, 2.0, 1.0))),
    //     // MeshMaterial3d(materials.add(Color::srgb_u8(255, 200, 150))),
    //     Transform::from_xyz(0.0, 1.0, 0.0),
    // ));
}

/// Holds a handle to an io task that is requesting a `ConnectToken` from the backend
#[derive(Resource)]
struct ConnectTokenRequestTask {
    auth_backend_addr: SocketAddr,
    task: Option<Task<ConnectToken>>,
}

/// If we have an io task that is waiting for a `ConnectToken`, we poll the task until completion,
/// then we retrieve the token and update the ClientConfig.
fn fetch_connect_token(
    mut connect_token_request: ResMut<ConnectTokenRequestTask>,
    client: Single<Entity, With<Client>>,
    mut commands: Commands,
) -> Result {
    if let Some(task) = &mut connect_token_request.task {
        if let Some(connect_token) = block_on(future::poll_once(task)) {
            info!("Received ConnectToken, starting connection!");
            let client = client.into_inner();
            commands
                .entity(client)
                .insert(NetcodeClient::new(Authentication::Token(connect_token), NetcodeConfig::default())?);
            commands.trigger_targets(Connect, client);
            connect_token_request.task = None;
        }
    }
    Ok(())
}

/// Component to identify the text displaying the client id
#[derive(Component)]
pub struct ClientIdText;

/// Get a ConnectToken via a TCP connection to the authentication server
async fn get_connect_token_from_auth_backend(auth_backend_address: SocketAddr) -> ConnectToken {
    let stream = tokio::net::TcpStream::connect(auth_backend_address)
        .await
        .expect(format!("Failed to connect to authentication server on {:?}", auth_backend_address).as_str());
    // wait for the socket to be readable
    stream.readable().await.unwrap();
    let mut buffer = [0u8; CONNECT_TOKEN_BYTES];
    match stream.try_read(&mut buffer) {
        Ok(n) if n == CONNECT_TOKEN_BYTES => {
            trace!("Received token bytes: {:?}. Token len: {:?}", buffer, buffer.len());
            ConnectToken::try_from_bytes(&buffer).expect("Failed to parse token from authentication server")
        }
        _ => {
            panic!("Failed to read token from authentication server")
        }
    }
}

/// Remove all entities when the client disconnect
fn on_disconnect(trigger: Trigger<OnInsert, Disconnected>, mut commands: Commands, debug_text: Query<Entity, With<ClientIdText>>) {
    for entity in debug_text.iter() {
        commands.entity(entity).despawn();
    }
}

#[derive(Component)]
struct StatusMessageMarker;

#[derive(Component)]
pub(crate) struct ClientButton;

pub(crate) fn update_button_text(client: Single<&Client>, mut text_query: Query<&mut Text, (With<Button>, With<ClientButton>)>) {
    if let Ok(mut text) = text_query.single_mut() {
        match client.state {
            ClientState::Disconnecting => {
                text.0 = "Disconnecting...".to_string();
            }
            ClientState::Disconnected => {
                text.0 = "Connect".to_string();
            }
            ClientState::Connecting => {
                text.0 = "Connecting...".to_string();
            }
            ClientState::Connected => {
                text.0 = "Disconnect".to_string();
            }
        }
    }
}

/// Listen for events to know when the client is connected, and spawn a text entity
/// to display the client id
pub(crate) fn handle_connection(
    trigger: Trigger<OnAdd, Connected>,
    query: Query<&LocalId, Or<((With<LinkOf>, With<Client>), Without<LinkOf>)>>,
    mut commands: Commands,
) {
    if let Ok(client_id) = query.get(trigger.target()) {
        commands.spawn((
            Text(format!("Client {}", client_id.0)),
            TextFont::from_font_size(30.0),
            ClientIdText,
        ));
    }
}
#[derive(Event, Debug)]
pub struct UpdateStatusMessage(pub String);

/// Listen for events to know when the client is disconnected, and print out the reason
/// of the disconnection
pub(crate) fn handle_disconnection(
    _trigger: Trigger<OnAdd, Disconnected>,
    mut commands: Commands,
    debug_text: Query<Entity, With<ClientIdText>>,
) {
    // TODO: add reason
    commands.trigger(UpdateStatusMessage(String::from("Disconnected")));
    for entity in debug_text.iter() {
        commands.entity(entity).despawn();
    }
}

/// Create a button that allow you to connect/disconnect to a server
/// When pressing Connect, we will start an asynchronous request via TCP to get a ConnectToken
/// that can be used to connect
pub(crate) fn spawn_connect_button(mut commands: Commands) {
    // commands.spawn(Camera2d);
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::FlexEnd,
            justify_content: JustifyContent::FlexEnd,
            flex_direction: FlexDirection::Row,
            ..default()
        })
        .with_children(|parent| {
            parent
                .spawn((
                    Text("Connect".to_string()),
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                    TextFont::from_font_size(20.0),
                    BorderColor(Color::BLACK),
                    Node {
                        width: Val::Px(150.0),
                        height: Val::Px(65.0),
                        border: UiRect::all(Val::Px(5.0)),
                        // horizontally center child text
                        justify_content: JustifyContent::Center,
                        // vertically center child text
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Button,
                    ClientButton,
                ))
                .observe(
                    |trigger: Trigger<Pointer<Click>>,
                     mut commands: Commands,
                     mut task_state: ResMut<ConnectTokenRequestTask>,
                     client: Single<(Entity, &Client)>| {
                        info!("Clicked connect button");
                        let (client_entity, client) = client.into_inner();
                        match client.state {
                            ClientState::Disconnected => {
                                info!("Starting task to get ConnectToken");

                                let auth_backend_addr = task_state.auth_backend_addr;
                                let task = IoTaskPool::get().spawn_local(Compat::new(async move {
                                    get_connect_token_from_auth_backend(auth_backend_addr).await
                                }));
                                task_state.task = Some(task);
                            }
                            _ => {
                                info!("Disconnecting from server");
                                commands.trigger_targets(Disconnect, client_entity);
                            }
                        };
                    },
                );
        });
}
