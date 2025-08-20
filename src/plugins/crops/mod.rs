pub mod crops_client;
pub mod crops_server;

use crate::prelude::*;
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

pub struct CropsPlugin;

impl Plugin for CropsPlugin {
    fn build(&self, app: &mut App) {
        app.replicate::<Crop>();
    }
}

#[derive(Debug, Clone, Component, Serialize, Deserialize, Default)]
struct CropPhase {
    pub model: String,
}

#[derive(Component, Deserialize, Serialize, Default)]
#[require(Replicated)]
pub struct Crop {
    pub(crate) name: String,
    pub(crate) growth: f32,
    pub(crate) growth_rate: f32,
    pub(crate) phases: Vec<CropPhase>,
    pub(crate) current_phase: u8,
}
