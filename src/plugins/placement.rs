use bevy::prelude::*;

use crate::plugins::farming::FarmPlot;
use crate::plugins::world::VoxelGrid;

#[derive(Resource, Default)]
pub struct PlotPlacement {
    active: bool,
    start_vxz: Option<IVec2>, // (x,z) voxel drag start
    hover_vxz: Option<IVec2>, // (x,z) voxel under cursor
    pub cell_voxels: UVec2,   // farm cell stride in voxels (1x1, 2x2…)
}

// What this plot should grow (None until chosen)
#[derive(Component, Default)]
pub struct PlotCrop {
    // pub species: Option<Handle<SpeciesDef>>, // if you already have SpeciesDef; else use an enum/string
}

// Optional: a simple “catalog” you control (fill in at startup)
#[derive(Resource)]
pub struct AvailableCrops(pub Vec<(String)>);
// e.g. AvailableCrops(vec![("Carrot".into(), server.load("species/carrot.plant.ron")), ...]);

// Track which plot we’re assigning right now
#[derive(Resource, Default)]
pub struct SelectedPlot(pub Option<Entity>);

// Fired when a new plot is created
#[derive(Event)]
pub struct PlotPlaced {
    pub plot: Entity,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<SelectedPlot>();
    app.add_event::<PlotPlaced>();
    app.init_resource::<PlotPlacement>();
    app.add_systems(Update, (toggle, hover, ghost, confirm));
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut p: ResMut<PlotPlacement>) {
    if keys.just_pressed(KeyCode::KeyF) {
        p.active = !p.active;
        p.start_vxz = None;
        p.hover_vxz = None;
        if p.cell_voxels == UVec2::ZERO {
            p.cell_voxels = UVec2::new(1, 1);
        }
    }
}

fn hover(
    mut p: ResMut<PlotPlacement>,
    vg: Res<VoxelGrid>,
    windows: Query<&Window>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
) {
    if !p.active {
        return;
    }

    let Ok((cam, xform)) = cam_q.single() else {
        return;
    };
    let Ok(win) = windows.single() else {
        return;
    };
    let Some(cur) = win.cursor_position() else {
        return;
    };
    let Ok(ray) = cam.viewport_to_world(xform, cur) else {
        return;
    };

    let denom: f32 = ray.direction.y;
    if denom.abs() < f32::EPSILON {
        return;
    }

    let plane_y: f32 = 0.0; // y=0 plane (top of your floor)
    let t: f32 = (plane_y - ray.origin.y) / denom;
    if !t.is_finite() || t <= 0.0 {
        return;
    }

    let hit = ray.origin + ray.direction * t;
    let local = hit - vg.origin;

    p.hover_vxz = Some(IVec2::new(
        (local.x / vg.voxel).floor() as i32,
        (local.z / vg.voxel).floor() as i32,
    ));
}

fn ghost(p: Res<PlotPlacement>, vg: Res<VoxelGrid>, mut gizmos: Gizmos) {
    if !p.active {
        return;
    }
    let (Some(a), Some(b)) = (p.start_vxz, p.hover_vxz) else {
        return;
    };

    let stride = p.cell_voxels.max(UVec2::new(1, 1));
    let minx = a.x.min(b.x);
    let minz = a.y.min(b.y);
    let maxx = a.x.max(b.x);
    let maxz = a.y.max(b.y);

    let ox = (minx / stride.x as i32) * stride.x as i32;
    let oz = (minz / stride.y as i32) * stride.y as i32;
    let sx = ((maxx - ox + 1 + stride.x as i32 - 1) / stride.x as i32) * stride.x as i32;
    let sz = ((maxz - oz + 1 + stride.y as i32 - 1) / stride.y as i32) * stride.y as i32;

    let y = 0.01;
    let min = vg.origin + Vec3::new(ox as f32 * vg.voxel, y, oz as f32 * vg.voxel);
    let max = vg.origin + Vec3::new((ox + sx) as f32 * vg.voxel, y, (oz + sz) as f32 * vg.voxel);
    let a = Vec3::new(min.x, y, min.z);
    let b = Vec3::new(max.x, y, min.z);
    let c = Vec3::new(max.x, y, max.z);
    let d = Vec3::new(min.x, y, max.z);

    let color = Color::srgba(1.0, 0.0, 1.0, 1.0);

    gizmos.line(a, b, color);
    gizmos.line(b, c, color);
    gizmos.line(c, d, color);
    gizmos.line(d, a, color);
}

fn confirm(
    buttons: Res<ButtonInput<MouseButton>>,
    mut plot_placement: ResMut<PlotPlacement>,
    voxel_grid: Res<VoxelGrid>,
    mut commands: Commands,
) {
    if !plot_placement.active {
        return;
    }

    if buttons.just_pressed(MouseButton::Right) {
        plot_placement.start_vxz = None;
        plot_placement.hover_vxz = None;
        return;
    }

    if buttons.just_pressed(MouseButton::Left) && plot_placement.start_vxz.is_none() {
        plot_placement.start_vxz = plot_placement.hover_vxz;
        return;
    }

    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let (Some(a), Some(b)) = (plot_placement.start_vxz, plot_placement.hover_vxz) else {
        return;
    };

    let stride = plot_placement.cell_voxels.max(UVec2::new(1, 1));
    let minx = a.x.min(b.x);
    let minz = a.y.min(b.y);
    let maxx = a.x.max(b.x);
    let maxz = a.y.max(b.y);

    let ox = (minx / stride.x as i32) * stride.x as i32;
    let oz = (minz / stride.y as i32) * stride.y as i32;
    let sx_vox = ((maxx - ox + 1 + stride.x as i32 - 1) / stride.x as i32) * stride.x as i32;
    let sz_vox = ((maxz - oz + 1 + stride.y as i32 - 1) / stride.y as i32) * stride.y as i32;

    let size_cells = UVec2::new((sx_vox as u32) / stride.x, (sz_vox as u32) / stride.y);
    if size_cells.x == 0 || size_cells.y == 0 {
        return;
    }

    let origin_world = voxel_grid.origin + Vec3::new(ox as f32 * voxel_grid.voxel, 0.0, oz as f32 * voxel_grid.voxel);
    let cell_world = Vec2::new(stride.x as f32 * voxel_grid.voxel, stride.y as f32 * voxel_grid.voxel);

    commands.spawn((
        Transform::from_translation(origin_world),
        GlobalTransform::default(),
        FarmPlot {
            size: size_cells,
            cell: cell_world,
        },
        super::farming::PlotOccupancy::default(),
        Name::new("FarmPlot"),
    ));
    plot_placement.start_vxz = None;
    plot_placement.hover_vxz = None;

    plot_placement.active = false;
}
