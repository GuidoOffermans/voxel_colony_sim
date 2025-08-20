use bevy::prelude::*;

#[derive(Resource, Clone, Copy)]
pub enum SimulationSpeed {
    Paused,
    X1,
    X2,
    X3,
}
impl SimulationSpeed {
    fn factor(self) -> f32 {
        match self {
            SimulationSpeed::Paused => 0.0,
            SimulationSpeed::X1 => 1.0,
            SimulationSpeed::X2 => 2.0,
            SimulationSpeed::X3 => 3.0,
        }
    }
}

#[derive(Resource, Clone)]
pub struct CalendarConfig {
    pub ticks_per_second: f64,
    pub seconds_per_minute: u32,
    pub minutes_per_hour: u32,
    pub hours_per_day: u32,
    pub months_per_year: u32,
    pub event_times: EventTimes,
    pub months: Vec<&'static str>,
}

#[derive(Clone, Copy)]
pub struct EventTimes {
    pub midnight: u32,
    pub sunrise_start: u32,
    pub sunrise: u32,
    pub sunrise_end: u32,
    pub midday: u32,
    pub sunset_start: u32,
    pub sunset: u32,
    pub sunset_end: u32,
}

impl Default for CalendarConfig {
    fn default() -> Self {
        Self {
            ticks_per_second: 10.0,
            seconds_per_minute: 60,
            minutes_per_hour: 60,
            hours_per_day: 24,
            months_per_year: 12,
            event_times: EventTimes {
                midnight: 0,
                sunrise_start: 4,
                sunrise: 6,
                sunrise_end: 8,
                midday: 12,
                sunset_start: 20,
                sunset: 22,
                sunset_end: 24,
            },
            months: vec![
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
        }
    }
}

#[derive(Resource, Default, Clone, Copy)]
pub struct Calendar {
    pub elapsed_seconds: f64, // total in-game seconds since day 0
    pub elapsed_ticks: u64,
}

impl Calendar {
    pub fn tick(&mut self) {
        self.elapsed_ticks += 1;
    }

    pub fn state(&self, cfg: &CalendarConfig) -> CalendarState {
        let ticks_per_second = cfg.ticks_per_second;
        let seconds_per_minute = cfg.seconds_per_minute;
        let mph = cfg.minutes_per_hour;
        let hpd = cfg.hours_per_day;
        let sph = seconds_per_minute * mph;
        let spd = sph * hpd;

        let total = self.elapsed_seconds.max(0.0).floor() as u64;
        let day = (total / spd as u64) as u32;
        let day_secs = (total % spd as u64) as u32;

        let hour = day_secs / sph;
        let rem = day_secs % sph;
        let minute = rem / seconds_per_minute;
        let second = rem % seconds_per_minute;

        CalendarState {
            day,
            hour,
            minute,
            second,
        }
    }
}

/// Derived snapshot (handy for UI / events).
#[derive(Clone, Copy, Debug, Default)]
pub struct CalendarState {
    pub day: u32,    // day 0+
    pub hour: u32,   // 0..hours_per_day-1
    pub minute: u32, // 0..minutes_per_hour-1
    pub second: u32, // 0..seconds_per_minute-1
}

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SimulationSpeed::X1);
        app.init_resource::<Calendar>();
        app.init_resource::<CalendarConfig>();
        app.add_systems(FixedUpdate, tick_calendar);
    }
}

fn tick_calendar(
    time: Res<Time<Fixed>>,
    mut vtime: ResMut<Time<Virtual>>,
    // calendar_config: Res<CalendarConfig>,
    // mut cal: ResMut<Calendar>,
    // mut last: Local<CalendarState>,
) {
    info!("Tick Fixed {:?}", time.delta_secs());
    info!("Tick Virtual {:?}", vtime.delta_secs());
    vtime.set_relative_speed(3.0);
}
