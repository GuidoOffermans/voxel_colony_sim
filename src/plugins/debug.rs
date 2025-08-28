use bevy::{
    app::App,
    dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin},
    diagnostic::FrameTimeDiagnosticsPlugin,
    prelude::*,
};

pub(crate) fn plugin(app: &mut App) {
    app.add_plugins((
        // LogDiagnosticsPlugin::default(),
        FrameTimeDiagnosticsPlugin::default(),
    ));
    app.add_plugins(FpsOverlayPlugin {
        config: FpsOverlayConfig {
            text_config: TextFont::default(),
            text_color: Color::srgb(0.0, 1.0, 0.0),
            refresh_interval: core::time::Duration::from_millis(300),
            enabled: true,
        },
    });

    app.add_systems(Update, customize_config);
}

fn customize_config(input: Res<ButtonInput<KeyCode>>, mut overlay: ResMut<FpsOverlayConfig>) {
    if input.just_pressed(KeyCode::F3) {
        overlay.enabled = !overlay.enabled;
    }
}
