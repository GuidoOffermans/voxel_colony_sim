use bevy::app::{App, Plugin};
use bevy::prelude::{Resource, Transform};
use bevy_replicon::prelude::AppRuleExt;
use std::net::IpAddr;

pub struct SharedPlugin;

impl Plugin for SharedPlugin {
    fn build(&self, app: &mut App) {
        app.replicate::<Transform>();
    }
}

#[derive(Resource)]
pub struct ServerConfig {
    pub port: u16,
}

#[derive(Resource)]
pub struct ClientConfig {
    pub port: u16,
    pub ip: IpAddr,
}
