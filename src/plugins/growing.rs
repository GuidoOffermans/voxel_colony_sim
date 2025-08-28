use crate::plugins::game_clock::{ticks_to_calendar, GameClock, GameClockConfig};
use bevy::prelude::*;
use serde::Deserialize;

use crate::plugins::crops::VoxelModels;
use crate::GameStates;

pub(crate) fn plugin(app: &mut App) {
    app.add_event::<GrowthStageAdvanced>();
    app.add_event::<GrowthCompleted>();
    app.add_systems(
        FixedUpdate,
        (grow_things, apply_growth_visuals).run_if(in_state(GameStates::Running)),
    );
    app.add_systems(
        FixedPostUpdate,
        (handle_growth_completed).run_if(in_state(GameStates::Running)),
    );
}

#[derive(Component, Deserialize, Default)]
pub struct Growable {
    /// Last game tick at which we applied growth.
    pub last_growth_tick: u64,
    /// Base growth per *game hour* at ideal conditions.
    pub base_growth_rate: f32,
    /// Progress in the current stage (0.0..=1.0). For single-stage items,
    /// this is the total completion.
    pub progress: f32,
    /// The current growth stage (0-based).
    pub current_stage: u8,

    pub growth_stages: Vec<GrowthPhase>,
}

/// Optional “phased” growth (e.g., swap models when a stage completes).
#[derive(Deserialize, Default, Clone)]
pub struct GrowthPhase {
    pub name: String,
    pub description: String,
    pub model_path: String,
}

/// Environment factors (add more as you like).
#[derive(Component, Default)]
pub struct Compost {
    pub mult: f32,
} // e.g., 1.0 = normal, 1.25 = +25%

#[derive(Component, Default)]
pub struct LocalLight {
    pub intensity: f32,
} // 0.0..1.0 (roof/shadow/lamps)

#[derive(Event, Copy, Clone)]
pub struct GrowthStageAdvanced {
    pub entity: Entity,
    pub new_stage: u8,
}

#[derive(Event)]
pub struct GrowthCompleted {
    pub entity: Entity,
}

#[derive(Component, Default)]
pub struct FullyGrown;

fn grow_things(
    game_clock_config: Res<GameClockConfig>,
    clock: Res<GameClock>,
    mut query: Query<
        (Entity, &mut Growable, Option<&Compost>, Option<&LocalLight>),
        Without<FullyGrown>,
    >,
    mut event_stage: EventWriter<GrowthStageAdvanced>,
    mut ev_done: EventWriter<GrowthCompleted>,
) {
    // info!("Found {:?} things to grow", query.iter().count());
    let now = clock.total_ticks();

    let (h, m, _s, _day, season, _year) = ticks_to_calendar(now, &game_clock_config);
    // let season_multiplier = season_mult(quadrum);
    // let daylight_multiplier = daylight_from_clock(h, m);

    let ticks_per_hour = game_clock_config.ticks_per_hour as f32;

    for (e, mut growth, compost, local_light) in &mut query {
        // First run for this entity? initialize and skip the jump.

        if growth.last_growth_tick == 0 {
            growth.last_growth_tick = now;
            continue;
        }

        let dt_ticks = now.saturating_sub(growth.last_growth_tick) as f32;
        if dt_ticks <= 0.0 {
            continue;
        }
        growth.last_growth_tick = now;

        let dt_hours = dt_ticks / ticks_per_hour;

        let compost_mult = compost.map(|c| c.mult).unwrap_or(1.0);
        let local_mult = local_light.map(|l| l.intensity).unwrap_or(1.0);
        // let light_mult = (daylight * local_mult).clamp(0.0, 1.0);

        // Final multiplier chain
        // let mult = season_multiplier

        let mut delta = growth.base_growth_rate * dt_hours;
        if delta <= 0.0 {
            continue;
        }

        growth.progress += delta;
        let last_stage = growth.growth_stages.len().saturating_sub(1) as u8;

        while growth.progress >= 1.0 && growth.current_stage < last_stage {
            growth.progress -= 1.0;
            growth.current_stage += 1;

            info!(
                "GrowthStageAdvanced, Prog:{}, Rate:{}, LastTick: {}, {}",
                growth.progress,
                growth.base_growth_rate,
                growth.last_growth_tick,
                growth.growth_stages[growth.current_stage as usize].name
            );

            event_stage.write(GrowthStageAdvanced {
                entity: e,
                new_stage: growth.current_stage,
            });
        }

        if growth.current_stage == last_stage && growth.progress >= 1.0 {
            growth.progress = 1.0;
            ev_done.write(GrowthCompleted { entity: e });
        }
    }
}

fn apply_growth_visuals(
    mut commands: Commands,
    mut ev: EventReader<GrowthStageAdvanced>,
    growth_q: Query<&Growable>,
    assets: Res<VoxelModels>,
) {
    for e in ev.read() {
        if let Ok(g) = growth_q.get(e.entity) {
            if let Some(phase) = g.growth_stages.get(e.new_stage as usize) {
                if let Some(handle) = assets.scenes.get(&phase.model_path) {
                    commands.entity(e.entity).insert(SceneRoot(handle.clone()));
                }
            }
        }
    }
}

fn handle_growth_completed(mut commands: Commands, mut ev: EventReader<GrowthCompleted>) {
    for e in ev.read() {
        info!("GrowthCompleted: {:?}", e.entity);
        commands.entity(e.entity).insert(FullyGrown);
    }
}
