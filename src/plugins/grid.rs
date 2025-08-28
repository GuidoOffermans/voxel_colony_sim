use bevy::app::{App, Startup, Update};
use bevy::color::Color;
use bevy::math::{UVec2, Vec2, Vec3};
use bevy::prelude::{
    Commands, Gizmos, GlobalTransform, Res, Resource,
    Transform,
};

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(Grid {
        origin: Vec3::new(0.0, 0.0, 0.0),
        y: 0.0,
        cell: Vec2::splat(1.0),
        size: UVec2::new(10, 6),
    });
    app.add_systems(Startup, spawn_grid_markers);

    // 3) Draw & pick every frame
    app.add_systems(Update, (draw_grid,));
}

#[derive(Resource, Clone, Copy)]
pub struct Grid {
    pub origin: Vec3, // world-space bottom-left corner on the XZ plane
    pub y: f32,       // height of the grid plane (usually 0.0)
    pub cell: Vec2,   // cell size (x along X, y along Z)
    pub size: UVec2,  // number of cells (nx, ny)
}

impl Grid {
    pub fn cell_center(&self, ij: UVec2) -> Vec3 {
        Vec3::new(
            self.origin.x + (ij.x as f32 + 0.5) * self.cell.x,
            self.y,
            self.origin.z + (ij.y as f32 + 0.5) * self.cell.y,
        )
    }
    pub fn world_to_cell(&self, p: Vec3) -> Option<UVec2> {
        let local = p - Vec3::new(self.origin.x, self.y, self.origin.z);
        let i = (local.x / self.cell.x).floor() as i32;
        let j = (local.z / self.cell.y).floor() as i32;
        if i >= 0 && j >= 0 && (i as u32) < self.size.x && (j as u32) < self.size.y {
            Some(UVec2::new(i as u32, j as u32))
        } else {
            None
        }
    }
    pub fn in_bounds(&self, ij: UVec2) -> bool {
        ij.x < self.size.x && ij.y < self.size.y
    }
    pub fn iter_cells(&self) -> impl Iterator<Item = UVec2> + '_ {
        (0..self.size.x).flat_map(move |x| (0..self.size.y).map(move |y| UVec2::new(x, y)))
    }
}

fn spawn_grid_markers(mut commands: Commands, grid: Res<Grid>) {
    for ij in grid.iter_cells() {
        let pos = grid.cell_center(ij);
        commands.spawn((
            Transform::from_translation(pos),
            GlobalTransform::default(),
            // your marker: GridCell { ij }, or a ghost mesh, etc.
        ));
    }
}

fn draw_grid(mut gizmos: Gizmos, grid: Res<Grid>) {
    let origin = grid.origin;
    let width = grid.size.x as f32 * grid.cell.x;
    let height = grid.size.y as f32 * grid.cell.y;
    let y = grid.y;

    // vertical lines (along Z)
    for ix in 0..=grid.size.x {
        let x = origin.x + ix as f32 * grid.cell.x;
        gizmos.line(
            Vec3::new(x, y, origin.z),
            Vec3::new(x, y, origin.z + height),
            Color::WHITE,
        );
    }
    // horizontal lines (along X)
    for iy in 0..=grid.size.y {
        let z = origin.z + iy as f32 * grid.cell.y;
        gizmos.line(
            Vec3::new(origin.x, y, z),
            Vec3::new(origin.x + width, y, z),
            Color::WHITE,
        );
    }
}

// fn pick_cell_3d(
//     windows: Query<&Window>,
//     cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>, // target the 3D camera
//     grid: Res<Grid>,
//     buttons: Res<ButtonInput<MouseButton>>,
// ) {
//     if !buttons.just_pressed(MouseButton::Left) { return; }
//
//     let (camera, cam_xform) = cam_q.single();
//     let Some(cursor) = windows.single().cursor_position() else { return; };
//     let Some(ray)    = camera.viewport_to_world(cam_xform, cursor) else { return; };
//
//     // Ray-plane intersection at y = grid.y
//     let denom = ray.direction.y;
//     if denom.abs() < f32::EPSILON { return; } // parallel to plane
//     let t = (grid.y - ray.origin.y) / denom;
//     if !t.is_finite() || t <= 0.0 { return; }
//
//     let hit = ray.origin + ray.direction * t;
//     if let Some(cell) = grid.world_to_cell(hit) {
//         info!("Clicked cell: {:?} at world {:?}", cell, grid.cell_center(cell));
//         // TODO: spawn seed, highlight, etc.
//     }
// }
