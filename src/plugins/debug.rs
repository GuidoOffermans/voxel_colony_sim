use bevy::app::App;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((
        // LogDiagnosticsPlugin::default(),
        FrameTimeDiagnosticsPlugin::default(),
    ));
}
