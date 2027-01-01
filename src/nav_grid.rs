use avian2d::prelude::*;
use bevy::prelude::*;

const ENTITY_DISTANCE: f32 = 25.0;

/// A grid of rectangular cells where a cell is traversable if and only if an entity's collider
/// fits inside of the cell.
#[derive(Component)]
pub struct NavGrid {
    /// The world position of the bottom-left grid point
    min: Vec2,
    /// The dimensions of the cell grid
    dimensions: IVec2,
    /// The side length of each square cell
    cell_size: f32,
    /// Which cells are traversable
    traversable: Vec<bool>,
}

impl NavGrid {
    /// Creates a new
    pub fn new(bounds: Rect, cell_size: f32) -> Self {
        let dimensions = (bounds.size() / cell_size).ceil().as_ivec2();
        Self {
            min: bounds.min,
            dimensions,
            cell_size,
            traversable: vec![false; (dimensions.x * dimensions.y) as usize],
        }
    }

    /// Returns the cell index corresponding to the cell which contains the given position
    pub fn index_at(&self, position: Vec2) -> IVec2 {
        ((position - self.min) / self.cell_size).floor().as_ivec2()
    }

    /// Returns the cell center corresponding to the given cell index
    pub fn center_of(&self, cell: IVec2) -> Vec2 {
        self.min + (cell.as_vec2() + 0.5) * self.cell_size
    }

    /// Checks whether the cell at the given index is traversable. Cells outside of the grid are
    /// always marked as non-traversable.
    pub fn is_traversable(&self, cell: IVec2) -> bool {
        self.traversable[(cell.y * self.dimensions.x + cell.x) as usize]
    }

    /// Iterates through the cells left to right, bottom to top.
    pub fn cells(&self) -> impl Iterator<Item = IVec2> + use<> {
        let dimensions = self.dimensions;
        // Collect rows then flatten
        (0..dimensions.y).flat_map(move |y| (0..dimensions.x).map(move |x| ivec2(x, y)))
    }

    /// Whether the given cell index is contained in the grid
    fn contains_cell(&self, cell: IVec2) -> bool {
        cell.cmpge(IVec2::ZERO).all() && cell.cmplt(self.dimensions).all()
    }

    ///
    fn traversable_index(&self, cell: IVec2) -> usize {
        (cell.y * self.dimensions.x + cell.x) as usize
    }
}

pub struct NavGridPlugin;

impl Plugin for NavGridPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedPostUpdate,
            build_nav_grid.after(PhysicsSystems::StepSimulation),
        )
        .add_systems(Update, debug_draw_nav_grid);
    }
}

fn build_nav_grid(
    new_bodies: Query<&RigidBody, Added<RigidBody>>,
    bodies: Query<(&RigidBody, &Collider, &Position, &Rotation)>,
    mut grids: Query<&mut NavGrid>,
) {
    // TODO: implement handling for kinematic and dynamic rigidbodies
    if !new_bodies.iter().any(RigidBody::is_static) {
        return;
    }

    for mut grid in &mut grids {
        for cell in grid.cells() {
            let center = grid.center_of(cell);
            let is_blocked = bodies.iter().filter(|(body, ..)| body.is_static()).any(
                |(_, collider, position, rotation)| {
                    collider.distance_to_point(position.0, *rotation, center, true)
                        < ENTITY_DISTANCE
                },
            );
        }
    }
}

fn debug_draw_nav_grid() {}
