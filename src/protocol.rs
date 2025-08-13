use bevy::math::Curve;
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq, Deref, DerefMut)]
pub struct CharacterPosition(pub Vec2);

impl Ease for CharacterPosition {
    fn interpolating_curve_unbounded(start: Self, end: Self) -> impl Curve<Self> {
        FunctionCurve::new(Interval::UNIT, move |t| {
            CharacterPosition(Vec2::lerp(start.0, end.0, t))
        })
    }
}

// Player
#[derive(Bundle)]
pub(crate) struct PlayerBundle {
    marker: Character,
}

#[derive(Component, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Character;

pub struct Channel1;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Message1(pub usize);


// Protocol
#[derive(Clone)]
pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        // app.register_type::<Inputs>();
        // messages
        app.add_message::<Message1>()
            .add_direction(NetworkDirection::ServerToClient);

        // inputs
        // app.add_plugins(input::native::InputPlugin::<Inputs>::default());
        // components
        app.register_component::<Character>();
            // .add_interpolation(InterpolationMode::Once);
            // .add_prediction(PredictionMode::Once)

        // app.register_component::<Transform>();
            // .add_interpolation(InterpolationMode::Full);
            // .add_prediction(PredictionMode::Full)
            // .add_linear_interpolation_fn();

        // app.register_component::<PlayerColor>()
        //     .add_prediction(PredictionMode::Once)
        //     .add_interpolation(InterpolationMode::Once);

        // channels
        app.add_channel::<Channel1>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
            .add_direction(NetworkDirection::ServerToClient);
    }
}