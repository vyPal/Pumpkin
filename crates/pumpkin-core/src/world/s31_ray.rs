//! Preserve the reference voxel sequence while avoiding three soft-double
//! additions and floors per ray step in the S31's local world.
use pumpkin_util::math::{position::BlockPos, vector3::Vector3};

const ONE: i32 = 1 << 24;
const MAX_STEPS: i32 = 64;

#[derive(Clone, Copy)]
pub(super) struct Origin {
    exact: Vector3<f64>,
    pub(super) base: BlockPos,
    fraction: [i32; 3],
    local: bool,
}

impl Origin {
    pub(super) fn new(pos: Vector3<f64>) -> Self {
        let local = [pos.x, pos.y, pos.z].into_iter().all(|v| v.abs() <= 4096.);
        let base = BlockPos::floored_v(pos);
        let fraction = |v, b: i32| ((v - f64::from(b)) * f64::from(ONE)) as i32;
        Self {
            exact: pos,
            base,
            fraction: if local {
                [
                    fraction(pos.x, base.0.x),
                    fraction(pos.y, base.0.y),
                    fraction(pos.z, base.0.z),
                ]
            } else {
                [0; 3]
            },
            local,
        }
    }

    pub(super) fn ray(self, x: i32, y: i32, z: i32) -> Ray {
        // The original x/7.5 - 1 is (2*x - 15)/15. Normalizing cancels
        // the common divisor. All three squares and their sum are exact.
        let axes = [x, y, z];
        let [a, b, c] = axes.map(|i| (2 * i - 15) as f32);
        let scale = (0.3f32 * ONE as f32) / (a * a + b * b + c * c).sqrt();
        Ray {
            origin: self,
            axes,
            step: 0,
            delta: [a, b, c].map(|v| (v * scale) as i32),
            relative: self.fraction,
            precise: None,
        }
    }
}

pub(super) struct Ray {
    origin: Origin,
    axes: [i32; 3],
    step: i32,
    delta: [i32; 3],
    relative: [i32; 3],
    precise: Option<(Vector3<f64>, Vector3<f64>)>,
}

impl Ray {
    /// Called only near a face, outside the local area, or on very long rays.
    /// Replay the same additions, since multiplying by step can round differently.
    #[cold]
    fn replay(&mut self) -> BlockPos {
        let [x, y, z] = self.axes.map(|i| f64::from(i) / 7.5 - 1.0);
        let norm = (x * x + y * y + z * z).sqrt();
        let delta = Vector3::new(x / norm * 0.3, y / norm * 0.3, z / norm * 0.3);
        let mut pos = self.origin.exact;
        for _ in 0..self.step {
            pos += delta;
        }
        self.precise = Some((pos, delta));
        BlockPos::floored_v(pos)
    }

    #[expect(
        clippy::inline_always,
        reason = "Keep the RV32 fixed-point state in the caller's ray loop"
    )]
    #[inline(always)]
    pub(super) fn advance(&mut self) -> BlockPos {
        if let Some((pos, delta)) = &mut self.precise {
            *pos += *delta;
            return BlockPos::floored_v(*pos);
        }
        self.step += 1;
        if !self.origin.local || self.step > MAX_STEPS {
            return self.replay();
        }
        // Each component is <= 0.3 * 2^24. Rounding the f32 constant,
        // sqrt, division and product costs < 2 units combined, conversion
        // costs < 1. Allow 8 per step plus 2 for the origin and f64 drift.
        // Over 64 steps the signed Q24 offsets stay below 21 blocks.
        let guard = self.step * 8 + 2;
        for (v, d) in self.relative.iter_mut().zip(self.delta) {
            *v += d;
            let fraction = *v & (ONE - 1);
            if fraction <= guard || fraction >= ONE - guard {
                return self.replay();
            }
        }
        let [x, y, z] = self.relative;
        let base = self.origin.base.0;
        BlockPos::new(base.x + (x >> 24), base.y + (y >> 24), base.z + (z >> 24))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_shell_rays_match_repeated_double_steps() {
        let mut fallbacks = 0;
        let mut fast = 0;
        for pos in [
            Vector3::new(-15.75, -63.99, 31.5),
            Vector3::new(8., 67., 8.),
            Vector3::new(-0.1, 0.25, 0.95),
            Vector3::new(-4096.0, 4095.999999999, -0.0),
            Vector3::new(9_000_000., 4.0, 0.),
            Vector3::new(-1.0_f64.next_down(), 0.3 / 3.0_f64.sqrt(), 0.25),
        ] {
            let origin = Origin::new(pos);
            for x in 0..16 {
                for y in 0..16 {
                    for z in 0..16 {
                        if [x, y, z].iter().all(|i| (1..15).contains(i)) {
                            continue;
                        }
                        let mut ray = origin.ray(x, y, z);
                        let [a, b, c] = [x, y, z].map(|i| f64::from(i) / 7.5 - 1.0);
                        let norm = (a * a + b * b + c * c).sqrt();
                        let mut p = pos;
                        for n in 1..=68 {
                            p.x += a / norm * 0.3;
                            p.y += b / norm * 0.3;
                            p.z += c / norm * 0.3;
                            assert_eq!(
                                ray.advance(),
                                BlockPos::floored_v(p),
                                "{x} {y} {z} step {n}"
                            );
                            if origin.local && n <= 24 {
                                if ray.precise.is_none() {
                                    fast += 1;
                                } else {
                                    fallbacks += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(fast > fallbacks * 10 && fallbacks > 0);
    }
}
