use crate::plugins::crops::{Crop, CropData, CropDataAssets};
use crate::plugins::game_clock::GameClock;
use crate::plugins::growing::{Growable, GrowthPhase};
use crate::{GameStates, VoxModel};
use bevy::app::{App, Startup, Update};
use bevy::math::{UVec2, Vec2, Vec3};
use bevy::platform::collections::HashSet;
use bevy::prelude::*;

pub(crate) fn plugin(app: &mut App) {
    app.add_event::<PlantRequested>();
    app.add_event::<PlantPlotRequested>();
    app.init_resource::<HoverState>();

    // app.add_systems(Startup, spawn_demo_plot);
    app.add_systems(
        Update,
        (
            draw_plots_gizmos,
            update_hover_from_cursor,
            click_to_request_plant,
            click_to_request_plant_plot, // <- new
            handle_plant_requests,
            draw_hover_highlight,
            draw_seed_ghosts,
        )
            .run_if(in_state(GameStates::Running)),
    );
}

// ── Components / Resources / Events ────────────────────────────────────────────

#[derive(Component)]
pub struct FarmPlot {
    pub size: UVec2, // cells (nx, ny)
    pub cell: Vec2,  // world units per cell (x→X, y→Z)
}

#[derive(Component, Default)]
pub struct PlotOccupancy {
    taken: HashSet<UVec2>, // which cells are occupied
}

#[derive(Component)]
pub struct SeedGhost {
    pub radius: f32, // in world units
} // simple visual for a planted-but-growing spot

#[derive(Event)]
pub struct PlantRequested {
    pub plot: Entity,
    pub cell: UVec2,
}

#[derive(Resource, Default)]
pub struct HoverState {
    pub plot: Option<Entity>,
    pub cell: Option<UVec2>,
    pub world_pos: Option<Vec3>,
}

#[derive(Event)]
pub struct PlantPlotRequested {
    pub plot: Entity,
}

// ── Spawn a demo plot ─────────────────────────────────────────────────────────

// fn spawn_demo_plot(mut commands: Commands) {
//     // A 12x8 plot at y = 0, each cell 1×1 units. Place wherever you like.
//     let plot = commands
//         .spawn((
//             Transform::from_xyz(0.0, 0.0, 0.0),
//             GlobalTransform::default(),
//             FarmPlot {
//                 size: UVec2::new(12, 8),
//                 cell: Vec2::splat(1.0),
//             },
//             PlotOccupancy::default(),
//             Name::new("FarmPlot"),
//         ))
//         .id();
//
//     // Optional: add a light and a camera somewhere else in your app.
//     // This sample assumes you already have a Camera3d in the scene.
//     info!("Spawned plot entity: {plot:?}");
// }

// ── Helpers ───────────────────────────────────────────────────────────────────

fn plot_plane_y(gt: &GlobalTransform) -> f32 {
    // For horizontal plots, the plane is Y = transform.y
    gt.translation().y
}

fn cell_center_world(plot: &FarmPlot, gt: &GlobalTransform, ij: UVec2) -> Vec3 {
    // Local center in plot space
    let local = Vec3::new(
        (ij.x as f32 + 0.5) * plot.cell.x,
        0.0,
        (ij.y as f32 + 0.5) * plot.cell.y,
    );
    // Transform to world
    gt.affine().transform_point3(local)
}

fn world_to_cell(plot: &FarmPlot, gt: &GlobalTransform, world: Vec3) -> Option<UVec2> {
    // Convert to plot-local (assumes no rotation around X/Z; for general rotations
    // use full ray/plane intersection in plot-local space)
    let inv = gt.affine().inverse();
    let local = inv.transform_point3(world);

    let i = (local.x / plot.cell.x).floor() as i32;
    let j = (local.z / plot.cell.y).floor() as i32;

    if i >= 0 && j >= 0 && (i as u32) < plot.size.x && (j as u32) < plot.size.y {
        Some(UVec2::new(i as u32, j as u32))
    } else {
        None
    }
}

fn plot_bounds(plot: &FarmPlot, gt: &GlobalTransform) -> (Vec3, Vec3) {
    // World-space AABB min/max on the plot plane (for quick rejection if you want)
    let min_local = Vec3::ZERO;
    let max_local = Vec3::new(
        plot.size.x as f32 * plot.cell.x,
        0.0,
        plot.size.y as f32 * plot.cell.y,
    );
    let min = gt.affine().transform_point3(min_local);
    let max = gt.affine().transform_point3(max_local);
    (min.min(max), min.max(max))
}

// ── Gizmos: draw plots and hovered cell ────────────────────────────────────────

fn draw_plots_gizmos(mut gizmos: Gizmos, plots: Query<(&FarmPlot, &GlobalTransform)>) {
    for (plot, gt) in &plots {
        let y = plot_plane_y(gt);
        let origin = gt.translation();
        let total_w = plot.size.x as f32 * plot.cell.x;
        let total_h = plot.size.y as f32 * plot.cell.y;

        // vertical lines
        for ix in 0..=plot.size.x {
            let x = origin.x + ix as f32 * plot.cell.x;
            gizmos.line(
                Vec3::new(x, y, origin.z),
                Vec3::new(x, y, origin.z + total_h),
                Color::srgb(1.0, 1.0, 1.0),
            );
        }
        // horizontal lines
        for iy in 0..=plot.size.y {
            let z = origin.z + iy as f32 * plot.cell.y;
            gizmos.line(
                Vec3::new(origin.x, y, z),
                Vec3::new(origin.x + total_w, y, z),
                Color::srgb(1.0, 1.0, 1.0),
            );
        }
    }
}

fn draw_hover_highlight(
    mut gizmos: Gizmos,
    hover: Res<HoverState>,
    plots: Query<(&FarmPlot, &GlobalTransform)>,
) {
    if let Some(plot_e) = hover.plot {
        if let Ok((plot, gt)) = plots.get(plot_e) {
            // Whole-plot outline
            let y = plot_plane_y(gt) + 0.02;
            let origin = gt.translation();
            let w = plot.size.x as f32 * plot.cell.x;
            let h = plot.size.y as f32 * plot.cell.y;

            let a = Vec3::new(origin.x, y, origin.z);
            let b = Vec3::new(origin.x + w, y, origin.z);
            let c = Vec3::new(origin.x + w, y, origin.z + h);
            let d = Vec3::new(origin.x, y, origin.z + h);

            let plot_col = Color::srgb(0.9, 0.7, 0.2);
            gizmos.line(a, b, plot_col);
            gizmos.line(b, c, plot_col);
            gizmos.line(c, d, plot_col);
            gizmos.line(d, a, plot_col);

            // Cell outline (if any)
            if let Some(cell) = hover.cell {
                let c = cell_center_world(plot, gt, cell);
                let half = Vec2::new(plot.cell.x * 0.5, plot.cell.y * 0.5);

                let a = Vec3::new(c.x - half.x, y, c.z - half.y);
                let b = Vec3::new(c.x + half.x, y, c.z - half.y);
                let d = Vec3::new(c.x + half.x, y, c.z + half.y);
                let e = Vec3::new(c.x - half.x, y, c.z + half.y);

                let cell_col = Color::srgb(0.2, 0.8, 0.2);
                gizmos.line(a, b, cell_col);
                gizmos.line(b, d, cell_col);
                gizmos.line(d, e, cell_col);
                gizmos.line(e, a, cell_col);
            }
        }
    }
}

// ── Hover & click picking ─────────────────────────────────────────────────────

fn update_hover_from_cursor(
    windows: Query<&Window>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    plots: Query<(Entity, &FarmPlot, &GlobalTransform)>,
    mut hover: ResMut<HoverState>,
) {
    let Ok((camera, cam_xform)) = cam_q.single() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        hover.plot = None;
        hover.cell = None;
        hover.world_pos = None;
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_xform, cursor) else {
        return;
    };

    // Check all plots; pick the one under the cursor. For multiple stacked plots,
    // you could choose the closest hit (largest t > 0).
    for (plot_e, plot, gt) in &plots {
        // Intersect ray with Y = plot.y plane
        let denom = ray.direction.y;
        if denom.abs() < f32::EPSILON {
            continue;
        }
        let y = plot_plane_y(gt);
        let t = (y - ray.origin.y) / denom;
        if !t.is_finite() || t <= 0.0 {
            continue;
        }

        let hit = ray.origin + ray.direction * t;

        // Optional quick AABB clip
        let (min, max) = plot_bounds(plot, gt);
        if hit.x < min.x - 0.001
            || hit.x > max.x + 0.001
            || hit.z < min.z - 0.001
            || hit.z > max.z + 0.001
        {
            continue;
        }

        if let Some(cell) = world_to_cell(plot, gt, hit) {
            hover.plot = Some(plot_e);
            hover.cell = Some(cell);
            hover.world_pos = Some(hit);
            return; // first match wins
        }
    }

    // nothing under cursor
    hover.plot = None;
    hover.cell = None;
    hover.world_pos = None;
}

fn click_to_request_plant_plot(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    hover: Res<HoverState>,
    mut ev: EventWriter<PlantPlotRequested>,
) {
    // Use SHIFT + LeftClick for “fill entire plot”
    let shift_down = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if shift_down && buttons.just_pressed(MouseButton::Left) {
        if let Some(plot) = hover.plot {
            ev.write(PlantPlotRequested { plot });
        }
    }
}

fn click_to_request_plant(
    buttons: Res<ButtonInput<MouseButton>>,
    hover: Res<HoverState>,
    mut ev: EventWriter<PlantRequested>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    if let (Some(plot), Some(cell)) = (hover.plot, hover.cell) {
        ev.write(PlantRequested { plot, cell });
    }
}

// ── Handle planting & occupancy ───────────────────────────────────────────────

// fn handle_plant_requests(
//     mut commands: Commands,
//     mut plots: Query<(&FarmPlot, &GlobalTransform, &mut PlotOccupancy)>,
//     mut ev: EventReader<PlantRequested>,
// ) {
//     for req in ev.read() {
//         let Ok((plot, gt, mut occ)) = plots.get_mut(req.plot) else {
//             continue;
//         };
//
//
//         if occ.taken.contains(&req.cell) {
//             info!("Cell {:?} already occupied", req.cell);
//             continue;
//         }
//
//         // Mark as occupied
//         occ.taken.insert(req.cell);
//
//         // Spawn a simple “seed ghost” marker at the cell center (replace with your real plant)
//         let pos = cell_center_world(plot, gt, req.cell);
//         commands.spawn((
//             Transform::from_translation(pos + Vec3::Y * 0.01), // tiny lift to avoid z-fight
//             GlobalTransform::default(),
//             SeedGhost,
//             Name::new(format!("Seed {:?}", req.cell)),
//         ));
//
//         info!("Planted at cell {:?}", req.cell);
//     }
// }
//
fn handle_plant_requests(
    mut commands: Commands,
    mut plots: Query<(&FarmPlot, &GlobalTransform, &mut PlotOccupancy)>,
    mut ev_cell: EventReader<PlantRequested>,
    mut ev_plot: EventReader<PlantPlotRequested>,
    asset_server: Res<AssetServer>,
    crops_assets: Res<CropDataAssets>,
    crop_datas: Res<Assets<CropData>>,
    game_clock: Res<GameClock>,
) {
    let crop = crop_datas.get(&crops_assets.crop_data).unwrap();
    // 4a) Whole-plot requests
    for req in ev_plot.read() {
        let Ok((plot, gt, mut occ)) = plots.get_mut(req.plot) else {
            continue;
        };

        for x in 0..plot.size.x {
            for y in 0..plot.size.y {
                let cell = UVec2::new(x, y);
                if occ.taken.contains(&cell) {
                    continue;
                }

                occ.taken.insert(cell);
                let pos = cell_center_world(plot, gt, cell);
                let r = 0.3 * plot.cell.x.min(plot.cell.y);
                commands
                    .spawn((
                        Transform::from_translation(pos + Vec3::Y * 0.01),
                        GlobalTransform::default(),
                        // SeedGhost { radius: r },
                        Name::new(format!("Seed {:?}", cell)),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Transform::from_scale(Vec3::splat(0.1))
                                .with_translation(Vec3::new(-0.3, 0.0, -0.3)),
                            Crop {
                                growth: 0.0,
                                name: "corn".to_string(),
                                growth_rate: crop.growth_duration, // per hour
                                current_phase: 0,
                                progress: 0.0,
                            },
                            Growable {
                                last_growth_tick: game_clock.total_ticks(),
                                base_growth_rate: 15.0,
                                progress: 0.0,
                                current_stage: 0,
                                growth_stages: crop
                                    .phases
                                    .iter()
                                    .map(|p| GrowthPhase {
                                        name: p.name.clone(),
                                        description: p.description.clone(),
                                        model_path: p.model.clone(),
                                    })
                                    .collect(),
                            },
                            SceneRoot(asset_server.load(crop.phases.first().unwrap().model.as_str())),
                        ));
                    });
            }
        }
        info!("Planted entire plot {:?}", req.plot);
    }

    // 4b) Single-cell requests
    for req in ev_cell.read() {
        let Ok((plot, gt, mut occ)) = plots.get_mut(req.plot) else {
            continue;
        };

        if occ.taken.contains(&req.cell) {
            info!("Cell {:?} already occupied", req.cell);
            continue;
        }
        occ.taken.insert(req.cell);

        let pos = cell_center_world(plot, gt, req.cell);
        let r = 0.3 * plot.cell.x.min(plot.cell.y);
        commands
            .spawn((
                Transform::from_translation(pos + Vec3::Y * 0.01),
                GlobalTransform::default(),
                // SeedGhost { radius: r },
                Name::new(format!("Seed {:?}", req.cell)),
            ))
            .with_children(|p| {
                p.spawn((
                    Transform::from_scale(Vec3::splat(0.1))
                        .with_translation(Vec3::new(-0.3, 0.0, -0.3)),
                    Crop {
                        growth: 0.0,
                        name: "corn".to_string(),
                        growth_rate: crop.growth_duration, // per hour
                        current_phase: 0,
                        progress: 0.0,
                    },
                    Growable {
                        last_growth_tick: game_clock.total_ticks(),
                        base_growth_rate: 15.0,
                        progress: 0.0,
                        current_stage: 0,
                        growth_stages: crop
                            .phases
                            .iter()
                            .map(|p| GrowthPhase {
                                name: p.name.clone(),
                                description: p.description.clone(),
                                model_path: p.model.clone(),
                            })
                            .collect(),
                    },
                    SceneRoot(asset_server.load(crop.phases.first().unwrap().model.as_str())),
                ));
            });
        info!("Planted at cell {:?}", req.cell);
    }
}

fn draw_seed_ghosts(mut gizmos: Gizmos, ghosts: Query<(&GlobalTransform, &SeedGhost)>) {
    for (gt, ghost) in &ghosts {
        let p = gt.translation();
        let y = p.y + 0.02;
        let r = ghost.radius;
        let col = Color::srgb(0.2, 0.9, 0.2);

        // stem
        gizmos.line(
            Vec3::new(p.x, y, p.z),
            Vec3::new(p.x, y, p.z + r * 0.6),
            col,
        );
        // leaves
        gizmos.line(
            Vec3::new(p.x, y, p.z + r * 0.3),
            Vec3::new(p.x - r * 0.6, y, p.z + r * 0.5),
            col,
        );
        gizmos.line(
            Vec3::new(p.x, y, p.z + r * 0.3),
            Vec3::new(p.x + r * 0.6, y, p.z + r * 0.5),
            col,
        );

        // little crosshair
        gizmos.line(
            Vec3::new(p.x - r * 0.4, y, p.z),
            Vec3::new(p.x + r * 0.4, y, p.z),
            col,
        );
        gizmos.line(
            Vec3::new(p.x, y, p.z - r * 0.4),
            Vec3::new(p.x, y, p.z + r * 0.4),
            col,
        );

        // optional: cell footprint box (nice for readability)
        // gizmos.rect(p + Vec3::Y*0.02, Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2), Vec2::splat(r*2.0), col);
        // ^ if your Bevy version has gizmos.rect; otherwise keep the lines above.
    }
}
