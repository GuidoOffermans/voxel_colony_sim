use bevy::app::App;
use bevy::prelude::*;
use strum::Display;

use crate::GameStates;

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(60.0));
    app.insert_resource(GameClockConfig::default());
    app.init_resource::<GameClock>();
    app.add_systems(
        OnEnter(GameStates::Running),
        (apply_start_time, spawn_game_clock_ui_advanced),
    );
    app.add_systems(
        FixedUpdate,
        tick_clock.run_if(in_state(GameStates::Running)),
    );
    app.add_systems(
        Update,
        update_game_clock_display.run_if(in_state(GameStates::Running)),
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Display)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

#[derive(Resource, Clone, Copy, Debug)]
pub struct CalendarStart {
    pub year: u32,
    pub season: Season,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl Default for CalendarStart {
    fn default() -> Self {
        Self {
            year: 1500,
            season: Season::Spring,
            day: 1,
            hour: 6,
            minute: 0,
            second: 0,
        }
    }
}

#[derive(Resource, Clone, Copy)]
pub struct GameClockConfig {
    pub ticks_per_hour: u32,   // 2_500
    pub hours_per_day: u32,    // 24
    pub days_per_season: u32,  // 15
    pub seasons_per_year: u32, // 4
}

impl Default for GameClockConfig {
    fn default() -> Self {
        Self {
            ticks_per_hour: 2_500,
            hours_per_day: 24,
            days_per_season: 15,
            seasons_per_year: 4,
        }
    }
}

impl GameClockConfig {
    pub fn ticks_per_day(&self) -> u64 {
        (self.ticks_per_hour as u64) * (self.hours_per_day as u64) // = 60_000
    }
    pub fn days_per_year(&self) -> u32 {
        self.days_per_season * self.seasons_per_year // = 60
    }
}

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct GameClock {
    pub runtime_ticks: u64, // ticks since "start"
    pub epoch_ticks: u64,   // ticks corresponding to chosen start date/time
}

impl GameClock {
    pub fn total_ticks(&self) -> u64 {
        self.epoch_ticks + self.runtime_ticks
    }
}

pub fn calendar_to_ticks(calender_start: CalendarStart, cfg: &GameClockConfig) -> u64 {
    let season_idx = match calender_start.season {
        Season::Spring => 0,
        Season::Summer => 1,
        Season::Autumn => 2,
        Season::Winter => 3,
    } as u64;

    let days_before = (calender_start.year.saturating_sub(1) as u64) * (cfg.days_per_year() as u64)
        + season_idx * (cfg.days_per_season as u64)
        + (calender_start.day.saturating_sub(1) as u64);

    let tpd = cfg.ticks_per_day();
    let seconds_in_day = (calender_start.hour as u64) * 3600
        + (calender_start.minute as u64) * 60
        + (calender_start.second as u64);
    let tick_of_day = (seconds_in_day * tpd + 43_200) / 86_400; // round to nearest tick

    days_before * tpd + tick_of_day
}

pub fn ticks_to_calendar(ticks_total: u64, cfg: &GameClockConfig) -> (u32, u32, u32, u32, Season, u32) {
    let tpd = cfg.ticks_per_day();
    let day_idx_total = (ticks_total / tpd) as u32; // days since epoch
    let tick_of_day = ticks_total % tpd;

    // time of day
    let hour = (tick_of_day / cfg.ticks_per_hour as u64) as u32;
    let rem = tick_of_day % cfg.ticks_per_hour as u64;
    let minute = ((rem * 60) / cfg.ticks_per_hour as u64) as u32;
    let second = (((rem * 3600) / cfg.ticks_per_hour as u64) % 60) as u32;

    // date
    let d_per_q = cfg.days_per_season; // 15
    let q_per_y = cfg.seasons_per_year; // 4
    let days_per_year = d_per_q * q_per_y; // 60

    let year = (day_idx_total / days_per_year) + 1;
    let day_in_year = day_idx_total % days_per_year;

    let q_idx = (day_in_year / d_per_q) % q_per_y; // 0..3
    let day = (day_in_year % d_per_q) + 1; // 1..15
    let season = match q_idx {
        0 => Season::Spring,
        1 => Season::Summer,
        2 => Season::Autumn,
        _ => Season::Winter,
    };

    (hour, minute, second, day, season, year)
}

fn apply_start_time(
    cfg: Res<GameClockConfig>,
    mut game_clock: ResMut<GameClock>,
    calendar_start: Option<Res<CalendarStart>>,
) {
    let s: CalendarStart = calendar_start.as_deref().copied().unwrap_or_default();
    game_clock.epoch_ticks = calendar_to_ticks(s, &cfg);
}

fn tick_clock(mut game_clock: ResMut<GameClock>, cfg: Res<GameClockConfig>) {
    game_clock.runtime_ticks = game_clock.runtime_ticks.wrapping_add(1);

    // let (h, m, s, day, season, year) = ticks_to_calendar(game_clock.total_ticks(), &cfg);
    // info!(
    //     "{}",
    //     format!("Year {year}, Season {season}, Day {day} — {h:02}:{m:02}:{s:02}")
    // );
}

fn rare_tick(gc: Res<GameClock>) -> bool {
    gc.total_ticks() % 250 == 0
} // ~4.16s @ 1×
fn long_tick(gc: Res<GameClock>) -> bool {
    gc.total_ticks() % 2000 == 0
} // ~33.33s @ 1×

//////////
// UI  //
////////

#[derive(Component)]
struct GameClockUi;

#[derive(Component)]
struct TimeDisplay;

#[derive(Component)]
struct DayDisplay;

#[derive(Component)]
struct YearDisplay;

fn update_game_clock_display(
    game_clock: Res<GameClock>,
    game_clock_config: Res<GameClockConfig>,
    mut q: Query<(
        &mut Text,
        Option<&TimeDisplay>,
        Option<&DayDisplay>,
        Option<&YearDisplay>,
    )>,
) {
    if !game_clock.is_changed() {
        return;
    }
    let (h, m, s, day, season, year) =
        ticks_to_calendar(game_clock.total_ticks(), &game_clock_config);

    for (mut text, is_time, is_day, is_year) in &mut q {
        if is_time.is_some() {
            **text = format!("{h:02}:{m:02}:{s:02}");
        }
        if is_day.is_some() {
            **text = format!("{season} - Day {day}");
        }
        if is_year.is_some() {
            **text = format!("Year {year}");
        }
    }
}

// // Even more complex example with nested layout using the new API
fn spawn_game_clock_ui_advanced(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(50.0),
            right: Val::Px(12.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(16.0)),
            row_gap: Val::Px(8.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        BorderRadius::all(Val::Px(12.0)),
        GameClockUi,
        children![
            (
                Node {
                    //     padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                // BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)),
                // BorderRadius::all(Val::Px(4.0)),
                children![(
                    Text::new("Year 1"),
                    YearDisplay,
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    // TextColor(Color::srgb(0.7, 0.8, 0.9)),
                )],
            ),
            (
                Node { ..default() },
                children![(
                    Text::new("Day 1"),
                    DayDisplay,
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.9, 0.9)),
                )],
            ),
            (
                Node { ..default() },
                // BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)),
                children![(
                    Text::new("00:00:00"),
                    TimeDisplay,
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ),],
            ),
        ],
    ));
}
//
// // Compact single-line version using the new API
// fn spawn_game_clock_ui_compact(mut commands: Commands) {
//     commands.spawn((
//         Node {
//             position_type: PositionType::Absolute,
//             top: Val::Px(12.0),
//             left: Val::Percent(50.0),
//             // translate: Transform::from_xyz(-50.0, 0.0, 0.0), // Center horizontally
//             flex_direction: FlexDirection::Row,
//             column_gap: Val::Px(16.0),
//             padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
//             align_items: AlignItems::Center,
//             ..default()
//         },
//         BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
//         BorderRadius::all(Val::Px(20.0)),
//         GameClockUi,
//         children![
//             // Time
//             (
//                 Text::new("00:00:00"),
//                 TimeDisplay,
//                 TextFont {
//                     font_size: 18.0,
//                     ..default()
//                 },
//                 TextColor(Color::WHITE),
//             ),
//             // Separator
//             (
//                 Text::new("|"),
//                 TextFont {
//                     font_size: 16.0,
//                     ..default()
//                 },
//                 TextColor(Color::srgba(1.0, 1.0, 1.0, 0.3)),
//             ),
//             // Date and weekday
//             (
//                 Node {
//                     flex_direction: FlexDirection::Column,
//                     align_items: AlignItems::Center,
//                     ..default()
//                 },
//                 children![
//                     (
//                         Text::new("January 1"),
//                         DateDisplay,
//                         TextFont {
//                             font_size: 14.0,
//                             ..default()
//                         },
//                         TextColor(Color::srgb(0.9, 0.9, 0.9)),
//                     ),
//                     (
//                         Text::new("Monday"),
//                         WeekdayDisplay,
//                         TextFont {
//                             font_size: 12.0,
//                             ..default()
//                         },
//                         TextColor(Color::srgb(0.7, 0.7, 0.7)),
//                     ),
//                 ],
//             ),
//             // Separator
//             (
//                 Text::new("|"),
//                 TextFont {
//                     font_size: 16.0,
//                     ..default()
//                 },
//                 TextColor(Color::srgba(1.0, 1.0, 1.0, 0.3)),
//             ),
//             // Year and season
//             (
//                 Text::new("Year 1 - Spring"),
//                 YearDisplay,
//                 TextFont {
//                     font_size: 14.0,
//                     ..default()
//                 },
//                 TextColor(Color::srgb(0.8, 0.9, 1.0)),
//             ),
//         ],
//     ));
// }
