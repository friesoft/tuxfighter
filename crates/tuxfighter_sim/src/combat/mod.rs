use bevy::prelude::*;

pub mod hazards;
pub mod resolution;

pub use hazards::resolve_barrels_bugs_and_bombs;
pub use resolution::{CombatRes, resolve_combat_and_victory};

/// Continuous swept segment-to-circle intersection test so fast plasma bolts NEVER tunnel through
/// or fail to hit an enemy regardless of framerate or lane position.
pub(crate) fn segment_circle_hit(p0: Vec2, p1: Vec2, center: Vec2, radius: f32) -> bool {
    let seg = p1 - p0;
    let len_sq = seg.length_squared();
    let closest = if len_sq < 1e-6 {
        p0
    } else {
        let t = ((center - p0).dot(seg) / len_sq).clamp(0.0, 1.0);
        p0 + seg * t
    };
    closest.distance_squared(center) <= radius * radius
}

/// Swept segment-vs-AABB hit test so solid armored `LaneObstacle` walls reliably block shots.
pub(crate) fn segment_aabb_hit(p0: Vec2, p1: Vec2, center: Vec2, half: Vec2, pad: f32) -> bool {
    let min = center - half - Vec2::splat(pad);
    let max = center + half + Vec2::splat(pad);
    let d = p1 - p0;
    let mut tmin = 0.0_f32;
    let mut tmax = 1.0_f32;
    for (p, dir, lo, hi) in [(p0.x, d.x, min.x, max.x), (p0.y, d.y, min.y, max.y)] {
        if dir.abs() < 1e-6 {
            if p < lo || p > hi {
                return false;
            }
        } else {
            let inv = 1.0 / dir;
            let mut t1 = (lo - p) * inv;
            let mut t2 = (hi - p) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}
