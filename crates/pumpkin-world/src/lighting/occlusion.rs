//! Shape occlusion. Vanilla `LightEngine.shapeOccludes`.
//!
//! Opacity stops most blocks. Stairs/slabs/farmland/… stop light where the two faces that
//! meet between two cells cover that face together, even at opacity 0.

use pumpkin_data::{BlockDirection, BlockState, BlockStateId};

pub const fn uses_shape_for_light_occlusion(state: &BlockState) -> bool {
    state.can_occlude() && state.use_shape_for_light_occlusion()
}

// One byte per state selects a row of flags and six partial mask IDs.
// The remaining bytes store 32-byte masks, with an explicit little-endian layout.
// See generator::regenerate_faces for the original Pumpkin algorithm.
const STATES: usize = BlockStateId::COUNT as usize;
const MASKS: usize = STATES + 8 * 53;
static PACKED: &[u8] = include_bytes!("s31-faces.bin");

#[derive(Clone, Copy, Default)]
struct Faces(u16);

impl Faces {
    const fn full(self, face: BlockDirection) -> bool {
        self.0 & (1 << face as u16) != 0
    }

    const fn partial(self, face: BlockDirection) -> bool {
        self.0 & (1 << (face as u16 + 8)) != 0
    }
}

#[inline]
fn row(id: BlockStateId) -> usize {
    STATES + usize::from(PACKED[id.as_u16() as usize]) * 8
}

#[inline]
fn mask_offset(id: BlockStateId, dir: BlockDirection) -> usize {
    MASKS + usize::from(PACKED[row(id) + 2 + dir as usize]) * 32
}

#[inline]
fn faces_of(state_id: BlockStateId) -> Faces {
    let i = row(state_id);
    Faces(u16::from_le_bytes([PACKED[i], PACKED[i + 1]]))
}

/// Whether `face` of `state_id` alone covers the whole face.
#[inline]
#[must_use]
pub fn face_occludes(state_id: BlockStateId, face: BlockDirection) -> bool {
    faces_of(state_id).full(face)
}

/// Whether any face of `state_id` can take part in occluding light.
#[inline]
#[must_use]
pub fn has_occluding_face(state_id: BlockStateId) -> bool {
    faces_of(state_id).0 != 0
}

/// Vanilla `shapeOccludes` -> `Shapes.faceShapeOccludes`: the face light leaves through and
/// the opposite face it enters through cover the whole face together.
#[inline]
#[must_use]
pub fn shape_occludes(from: BlockStateId, to: BlockStateId, dir: BlockDirection) -> bool {
    let entered = dir.opposite();
    let (from_faces, to_faces) = (faces_of(from), faces_of(to));
    if from_faces.full(dir) || to_faces.full(entered) {
        return true;
    }
    if !(from_faces.partial(dir) && to_faces.partial(entered)) {
        return false;
    }
    let a = mask_offset(from, dir);
    let b = mask_offset(to, entered);
    (0..32).all(|i| PACKED[a + i] | PACKED[b + i] == u8::MAX)
}

/// Whether sky light coming down out of `above` cannot reach `state` undimmed.
#[inline]
#[must_use]
pub fn blocks_sky_into(above: BlockStateId, state: BlockStateId) -> bool {
    crate::lighting::opacity_of(state) > 0 || shape_occludes(above, state, BlockDirection::Down)
}

/// Highest cell from `top_y` down to `bottom_y` that direct sky does not reach, or
/// `bottom_y - 1` when it reaches all of them. The cell above `top_y` must be open.
pub fn sky_ceiling(
    top_y: i32,
    bottom_y: i32,
    mut state_at: impl FnMut(i32) -> BlockStateId,
) -> i32 {
    let mut above = BlockStateId::AIR;
    for y in (bottom_y..=top_y).rev() {
        let state = state_at(y);
        if blocks_sky_into(above, state) {
            return y;
        }
        above = state;
    }
    bottom_y - 1
}

#[cfg(test)]
mod tests {
    use super::shape_occludes;
    use pumpkin_data::block_properties::SlabType;
    use pumpkin_data::{Block, BlockDirection, BlockStateId, Property};

    fn slab(kind: SlabType) -> BlockStateId {
        Block::OAK_SLAB
            .from_properties(&[Property::SlabType(kind), Property::Waterlogged(false)])
            .to_state_id(&Block::OAK_SLAB)
    }

    /// Vanilla `Shapes.faceShapeOccludes` joins both faces: a bottom and a top slab side by
    /// side cover the shared face together, though neither covers it alone.
    #[test]
    fn two_half_faces_that_cover_the_face_together_occlude() {
        let bottom = slab(SlabType::Bottom);
        let top = slab(SlabType::Top);
        assert!(shape_occludes(bottom, top, BlockDirection::East));
        assert!(!shape_occludes(bottom, bottom, BlockDirection::East));
        assert!(!shape_occludes(
            bottom,
            Block::AIR.default_state.id,
            BlockDirection::East
        ));
    }
}

#[cfg(test)]
mod generator {
    use super::*;
    use pumpkin_data::{Block, block_properties::COLLISION_SHAPES};
    use pumpkin_util::math::boundingbox::BoundingBox;
    use std::sync::LazyLock;
    type FaceMask = [u64; 4];
    const FULL_MASK: FaceMask = [u64::MAX; 4];

    struct FaceTable {
        faces: Box<[Faces]>,
        /// Per state and face, the index into `masks` of a partial face.
        partial: Box<[[u16; 6]]>,
        /// The distinct partial face shapes, a few dozen in vanilla.
        masks: Vec<FaceMask>,
    }

    /// Vanilla `getOcclusionShape`: the outline shape, except where a block class overrides it.
    fn occlusion_boxes(state: &BlockState) -> impl Iterator<Item = &'static BoundingBox> {
        let block = Block::from_state_id(state.id);
        // `LecternBlock` and `SculkShriekerBlock` override `getOcclusionShape` with their
        // collision shape.
        let shapes = if block == &Block::LECTERN || block == &Block::SCULK_SHRIEKER {
            state.collision_shapes
        } else {
            state.outline_shapes
        };
        shapes.iter().map(|&id| &COLLISION_SHAPES[id as usize])
    }

    /// Vanilla `VoxelShape.getFaceShape`: the slice of the shape that lies on `face`.
    fn face_mask(state: &BlockState, face: BlockDirection) -> FaceMask {
        let axis = match face {
            BlockDirection::Down | BlockDirection::Up => 1,
            BlockDirection::North | BlockDirection::South => 2,
            BlockDirection::West | BlockDirection::East => 0,
        };
        let positive = matches!(
            face,
            BlockDirection::Up | BlockDirection::South | BlockDirection::East
        );
        // The two axes of the face plane, in a fixed order so opposite faces line up.
        let (u_axis, v_axis) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let coord = |v: &pumpkin_util::math::vector3::Vector3<f64>, axis: usize| match axis {
            0 => v.x,
            1 => v.y,
            _ => v.z,
        };

        let mut mask = [0u64; 4];
        for shape in occlusion_boxes(state) {
            let touches = if positive {
                coord(&shape.max, axis) > 0.999_999_9
            } else {
                coord(&shape.min, axis) < 1.0e-7
            };
            if !touches {
                continue;
            }
            for u in 0..16 {
                let cu = (f64::from(u) + 0.5) / 16.0;
                if cu < coord(&shape.min, u_axis) || cu > coord(&shape.max, u_axis) {
                    continue;
                }
                for v in 0..16 {
                    let cv = (f64::from(v) + 0.5) / 16.0;
                    if cv < coord(&shape.min, v_axis) || cv > coord(&shape.max, v_axis) {
                        continue;
                    }
                    let bit = (u * 16 + v) as usize;
                    mask[bit / 64] |= 1 << (bit % 64);
                }
            }
        }
        mask
    }

    static FACE_TABLE: LazyLock<FaceTable> = LazyLock::new(|| {
        let count = BlockStateId::COUNT as usize;
        let mut faces = vec![Faces::default(); count].into_boxed_slice();
        let mut partial = vec![[0u16; 6]; count].into_boxed_slice();
        let mut masks: Vec<FaceMask> = Vec::new();
        for raw in 0..count {
            let Some(state_id) = BlockStateId::new(raw as u16) else {
                continue;
            };
            let state = BlockState::from_id(state_id);
            if !uses_shape_for_light_occlusion(state) {
                continue;
            }
            for face in BlockDirection::all() {
                let mask = face_mask(state, face);
                if mask == FULL_MASK {
                    faces[raw].0 |= 1 << face as u16;
                } else if mask != [0; 4] {
                    faces[raw].0 |= 1 << (face as u16 + 8);
                    let index = masks.iter().position(|m| *m == mask).unwrap_or_else(|| {
                        masks.push(mask);
                        masks.len() - 1
                    });
                    partial[raw][face as usize] = index as u16;
                }
            }
        }
        FaceTable {
            faces,
            partial,
            masks,
        }
    });

    fn packed_faces() -> Vec<u8> {
        let table = &*FACE_TABLE;
        let mut shapes = Vec::new();
        let mut bytes = Vec::new();
        for (state, &faces) in table.faces.iter().enumerate() {
            let mut row = [0u8; 8];
            row[..2].copy_from_slice(&faces.0.to_le_bytes());
            for dir in BlockDirection::all() {
                if faces.partial(dir) {
                    row[2 + dir as usize] =
                        u8::try_from(table.partial[state][dir as usize]).unwrap();
                }
            }
            let idx = shapes.iter().position(|v| *v == row).unwrap_or_else(|| {
                shapes.push(row);
                shapes.len() - 1
            });
            bytes.push(u8::try_from(idx).unwrap());
        }
        println!(
            "{} states, {} shapes, {} masks",
            bytes.len(),
            shapes.len(),
            table.masks.len()
        );
        bytes.extend(shapes.into_iter().flatten());
        assert_eq!(
            MASKS,
            bytes.len(),
            "update MASKS if the number of shapes changes"
        );
        for mask in &table.masks {
            for word in mask {
                bytes.extend_from_slice(&word.to_le_bytes());
            }
        }
        bytes
    }

    #[test]
    #[ignore = "regenerate after changing generated block states or collision shapes"]
    fn regenerate_faces() {
        std::fs::write("src/lighting/s31-faces.bin", packed_faces()).unwrap();
    }

    #[test]
    fn packed_faces_match_all_block_states() {
        assert_eq!(packed_faces(), PACKED);
    }
}
