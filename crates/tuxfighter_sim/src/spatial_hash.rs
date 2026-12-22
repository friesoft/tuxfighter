use bevy::prelude::*;
use std::collections::HashMap;

/// Uniform 2D spatial hash grid rebuilt once per `FixedUpdate` tick for O(N) neighbor queries.
#[derive(Resource, Debug)]
pub struct SpatialHashGrid {
    cell_size: f32,
    cells: HashMap<(i32, i32), Vec<Entity>>,
}

impl Default for SpatialHashGrid {
    fn default() -> Self {
        Self::new(1.1)
    }
}

impl SpatialHashGrid {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size: cell_size.max(0.25),
            cells: HashMap::with_capacity(256),
        }
    }

    pub fn clear(&mut self) {
        for bucket in self.cells.values_mut() {
            bucket.clear();
        }
    }

    #[inline]
    fn cell_coords(&self, pos: Vec2) -> (i32, i32) {
        (
            (pos.x / self.cell_size).floor() as i32,
            (pos.y / self.cell_size).floor() as i32,
        )
    }

    pub fn insert(&mut self, entity: Entity, pos: Vec2) {
        let key = self.cell_coords(pos);
        self.cells.entry(key).or_default().push(entity);
    }

    /// Visits all entities in the 3x3 cell neighborhood around `pos`.
    pub fn query_neighbors(&self, pos: Vec2, mut f: impl FnMut(Entity)) {
        let (cx, cy) = self.cell_coords(pos);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(bucket) = self.cells.get(&(cx + dx, cy + dy)) {
                    for &entity in bucket {
                        f(entity);
                    }
                }
            }
        }
    }
}
