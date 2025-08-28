use bevy::prelude::*;
use std::time::Duration;

use crate::GameStates;

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(SimulationSpeed::X1);
    app.add_systems(
        OnEnter(GameStates::Running),
        (cap_max_delta, spawn_speed_hud),
    );
    app.add_systems(
        Update,
        (hotkeys_set_speed, apply_sim_speed, update_speed_text)
            .run_if(in_state(GameStates::Running)),
    );
    app.add_systems(FixedUpdate, tick_time.run_if(in_state(GameStates::Running)));
    app.add_systems(OnExit(GameStates::Running), despawn_speed_hud);
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulationSpeed {
    Paused,
    X1,
    X2,
    X3,
    XDev,
}

impl SimulationSpeed {
    fn speed(self) -> f32 {
        match self {
            SimulationSpeed::Paused => 0.0,
            SimulationSpeed::X1 => 1.0,
            SimulationSpeed::X2 => 3.0,
            SimulationSpeed::X3 => 6.0,
            SimulationSpeed::XDev => 15.0,
        }
    }
}

fn tick_time(time_fixed: Res<Time<Fixed>>, vtime: Res<Time<Virtual>>) {
    // info!("Fixed dt:   {}", time_fixed.delta_secs());
    // info!("Virtual dt: {}", vtime.delta_secs());
}

fn apply_sim_speed(speed: Res<SimulationSpeed>, mut vtime: ResMut<Time<Virtual>>) {
    if !speed.is_changed() {
        return;
    }
    match *speed {
        SimulationSpeed::Paused => vtime.pause(),
        _ => {
            vtime.unpause();
            vtime.set_relative_speed(speed.speed());
        }
    }
    info!("Sim speed => {:?}", *speed);
}

fn hotkeys_set_speed(keys: Res<ButtonInput<KeyCode>>, mut speed: ResMut<SimulationSpeed>) {
    if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Numpad1) {
        *speed = SimulationSpeed::X1;
    } else if keys.just_pressed(KeyCode::Digit2) || keys.just_pressed(KeyCode::Numpad2) {
        *speed = SimulationSpeed::X2;
    } else if keys.just_pressed(KeyCode::Digit3) || keys.just_pressed(KeyCode::Numpad3) {
        *speed = SimulationSpeed::X3;
    } else if keys.just_pressed(KeyCode::Digit4) || keys.just_pressed(KeyCode::Numpad4) {
        *speed = SimulationSpeed::XDev;
    } else if keys.just_pressed(KeyCode::Digit0) || keys.just_pressed(KeyCode::Numpad0) {
        *speed = SimulationSpeed::Paused;
    }
}

fn cap_max_delta(mut vtime: ResMut<Time<Virtual>>) {
    vtime.set_max_delta(Duration::from_millis(50)); // ~20 FPS cap on single-frame catch-up
}

// Marker for the HUD and the dynamic value span
#[derive(Component)]
struct SpeedHud;

#[derive(Component)]
struct SpeedValue;

fn spawn_speed_hud(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            ..default()
        },
        SpeedHud,
        children![(
            (
                Text::new("Speed: "),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE)
            ),
            children![(
                TextSpan::new("1x"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                SpeedValue
            )]
        )],
    ));
}

fn update_speed_text(
    speed: Res<SimulationSpeed>,
    v_time: Res<Time<Virtual>>,
    mut q: Query<&mut TextSpan, With<SpeedValue>>,
) {
    // if !speed.is_changed() {
    //     return;
    // }
    let target = match *speed {
        SimulationSpeed::Paused => "Paused".to_string(),
        SimulationSpeed::X1 => "1x".to_string(),
        SimulationSpeed::X2 => "2x".to_string(),
        SimulationSpeed::X3 => "3x".to_string(),
        SimulationSpeed::XDev => "DEV 15x".to_string(),
    };
    let effective = format!("{:.2}x", v_time.relative_speed());

    if let Ok(mut span) = q.single_mut() {
        // Replace the span's text
        *span = TextSpan::new(format!("{target} ({effective})"));
    }
}

fn despawn_speed_hud(mut commands: Commands, q: Query<Entity, With<SpeedHud>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}
