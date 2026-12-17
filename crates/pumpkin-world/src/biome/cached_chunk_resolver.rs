use std::sync::PoisonError;

use dashmap::DashMap;
use pumpkin_util::math::{square_f64, vector2::Vector2};
use rustc_hash::FxBuildHasher;

use crate::chunk::ChunkData;
use crate::chunk::palette::SectionBiomePalette;

use crate::level::SyncChunk;

const QUART_PER_SECTION: usize = 4;
const MARGIN: i32 = 1;
const SIZE: usize = 6;
const CELLS: usize = 5;

pub struct CachedChunkBiomeResolver {
    noise_biomes: Box<[u8]>,
    fiddle: Box<[[i16; 3]]>,
    y_size: usize,
    min_quart_x: i32,
    min_quart_y: i32,
    min_quart_z: i32,
}

impl CachedChunkBiomeResolver {
    // Vanilla reads the margin from neighbours that are at least at the noise biome status. A
    // neighbour that isn't loaded here is replaced by the chunk's own edge.
    #[must_use]
    pub fn new(
        chunk: &ChunkData,
        loaded_chunks: &DashMap<Vector2<i32>, SyncChunk, FxBuildHasher>,
        biome_zoom_seed: i64,
    ) -> Self {
        let chunk_min_quart_x = chunk.x << 2;
        let chunk_min_quart_z = chunk.z << 2;
        let min_quart_x = chunk_min_quart_x - MARGIN;
        let min_quart_y = (chunk.section.min_y >> 2) - MARGIN;
        let min_quart_z = chunk_min_quart_z - MARGIN;
        let y_size = chunk.section.count * QUART_PER_SECTION + 2 * MARGIN as usize;
        let len = SIZE * y_size * SIZE;
        let mut noise_biomes = vec![0u8; len].into_boxed_slice();
        let mut fiddle = vec![[0; 3]; len].into_boxed_slice();
        let own_pos = Vector2::new(chunk.x, chunk.z);

        for x in 0..SIZE {
            for z in 0..SIZE {
                let quart_x = min_quart_x + x as i32;
                let quart_z = min_quart_z + z as i32;
                let pos = Vector2::new(quart_x >> 2, quart_z >> 2);
                let neighbour = if pos == own_pos {
                    None
                } else {
                    loaded_chunks.get(&pos).map(|entry| entry.value().clone())
                };
                let (source, source_x, source_z) = neighbour.as_deref().map_or_else(
                    || {
                        (
                            chunk,
                            quart_x.clamp(chunk_min_quart_x, chunk_min_quart_x + 3),
                            quart_z.clamp(chunk_min_quart_z, chunk_min_quart_z + 3),
                        )
                    },
                    |neighbour| (neighbour, quart_x, quart_z),
                );

                let sections = source
                    .section
                    .biome_sections
                    .read()
                    .unwrap_or_else(PoisonError::into_inner);
                let source_min_quart_y = source.section.min_y >> 2;
                let source_max_rel_y = (sections.len() * QUART_PER_SECTION).max(1) as i32 - 1;
                for y in 0..y_size {
                    let index = Self::index(x, y, z, y_size);
                    let quart_y = min_quart_y + y as i32;
                    let rel_y = (quart_y - source_min_quart_y).clamp(0, source_max_rel_y);
                    noise_biomes[index] =
                        sections.get((rel_y >> 2) as usize).map_or(0, |section| {
                            section.get(
                                (source_x & 3) as usize,
                                (rel_y & 3) as usize,
                                (source_z & 3) as usize,
                            )
                        });
                    fiddle[index] = raw_offset(biome_zoom_seed, quart_x, quart_y, quart_z);
                }
            }
        }

        Self {
            noise_biomes,
            fiddle,
            y_size,
            min_quart_x,
            min_quart_y,
            min_quart_z,
        }
    }

    #[must_use]
    pub fn fill_sections(&self) -> Box<[SectionBiomePalette]> {
        let sections = (self.y_size - 2 * MARGIN as usize) / QUART_PER_SECTION;
        (0..sections)
            .map(|index| self.fill_section(index))
            .collect()
    }

    #[must_use]
    pub fn fill_section(&self, section_index: usize) -> SectionBiomePalette {
        let min_quart_y_in_section = section_index * QUART_PER_SECTION + MARGIN as usize;
        let noise_biome = self.noise_biome(1, min_quart_y_in_section, 1);
        if !self.has_several_possible_biomes(min_quart_y_in_section, noise_biome) {
            return SectionBiomePalette::Homogeneous(noise_biome);
        }

        let min_quart_y_below_section = min_quart_y_in_section - 1;
        let mut uniform_cells = [None; CELLS * CELLS * CELLS];
        for quart_x in 0..CELLS {
            for quart_y in 0..CELLS {
                for quart_z in 0..CELLS {
                    uniform_cells[(quart_x * CELLS + quart_y) * CELLS + quart_z] =
                        self.uniform_cell(quart_x, min_quart_y_below_section + quart_y, quart_z);
                }
            }
        }

        let min_x = (self.min_quart_x + MARGIN) << 2;
        let min_y = ((self.min_quart_y + MARGIN) << 2) + (section_index as i32) * 16;
        let min_z = (self.min_quart_z + MARGIN) << 2;
        // Block b of an axis lies in interpolation cell (b + 2) / 4, see
        // getInterpolationCellStart/End.
        SectionBiomePalette::from_fn(|x, y, z| {
            let cell = (((x + 2) >> 2) * CELLS + ((y + 2) >> 2)) * CELLS + ((z + 2) >> 2);
            uniform_cells[cell].unwrap_or_else(|| {
                self.get_biome(min_x + x as i32, min_y + y as i32, min_z + z as i32)
            })
        })
    }

    fn has_several_possible_biomes(&self, min_quart_y_in_section: usize, first: u8) -> bool {
        (0..SIZE).any(|x| {
            (0..SIZE).any(|z| {
                (0..SIZE).any(|y| self.noise_biome(x, min_quart_y_in_section + y - 1, z) != first)
            })
        })
    }

    fn uniform_cell(&self, quart_x: usize, quart_y: usize, quart_z: usize) -> Option<u8> {
        let first = self.noise_biome(quart_x, quart_y, quart_z);
        let uniform = (0..8).all(|corner| {
            self.noise_biome(
                quart_x + ((corner >> 2) & 1),
                quart_y + ((corner >> 1) & 1),
                quart_z + (corner & 1),
            ) == first
        });
        uniform.then_some(first)
    }

    fn get_biome(&self, x: i32, y: i32, z: i32) -> u8 {
        let abs_x = x - 2;
        let abs_y = y - 2;
        let abs_z = z - 2;
        let parent_x = ((abs_x >> 2) - self.min_quart_x) as usize;
        let parent_y = ((abs_y >> 2) - self.min_quart_y) as usize;
        let parent_z = ((abs_z >> 2) - self.min_quart_z) as usize;
        let fract_x = (abs_x & 3) * 2560;
        let fract_y = (abs_y & 3) * 2560;
        let fract_z = (abs_z & 3) * 2560;

        let mut min_i = 0;
        let mut min_fiddled_distance = i32::MAX;
        let mut tied = false;
        for i in 0..8 {
            let x_even = (i & 4) == 0;
            let y_even = (i & 2) == 0;
            let z_even = (i & 1) == 0;
            let corner = Self::index(
                if x_even { parent_x } else { parent_x + 1 },
                if y_even { parent_y } else { parent_y + 1 },
                if z_even { parent_z } else { parent_z + 1 },
                self.y_size,
            );
            let fiddle = self.fiddle[corner];
            // Work in 1/10240 units. A quarter block is 2560 units and
            // the offset is (sample - 512) * 9. Even 3 * (10240 + 4608)^2
            // fits i32. A one-unit squared gap dwarfs f64 rounding error.
            let dx = fract_x - if x_even { 0 } else { 10240 } + 9 * i32::from(fiddle[0]);
            let dy = fract_y - if y_even { 0 } else { 10240 } + 9 * i32::from(fiddle[1]);
            let dz = fract_z - if z_even { 0 } else { 10240 } + 9 * i32::from(fiddle[2]);
            let next = dx * dx + dy * dy + dz * dz;
            if min_fiddled_distance == next {
                tied = true;
            } else if min_fiddled_distance > next {
                tied = false;
                min_i = i;
                min_fiddled_distance = next;
            }
        }

        if tied {
            return self.resolve_tie(x, y, z);
        }
        self.noise_biome(
            if (min_i & 4) == 0 {
                parent_x
            } else {
                parent_x + 1
            },
            if (min_i & 2) == 0 {
                parent_y
            } else {
                parent_y + 1
            },
            if (min_i & 1) == 0 {
                parent_z
            } else {
                parent_z + 1
            },
        )
    }

    // Match the exact f64 evaluation order when integer distances coincide.
    fn resolve_tie(&self, x: i32, y: i32, z: i32) -> u8 {
        let abs_x = x - 2;
        let abs_y = y - 2;
        let abs_z = z - 2;
        let parent_x = ((abs_x >> 2) - self.min_quart_x) as usize;
        let parent_y = ((abs_y >> 2) - self.min_quart_y) as usize;
        let parent_z = ((abs_z >> 2) - self.min_quart_z) as usize;
        let fract_x = f64::from(abs_x & 3) / 4.0;
        let fract_y = f64::from(abs_y & 3) / 4.0;
        let fract_z = f64::from(abs_z & 3) / 4.0;

        let mut min_i = 0;
        let mut min_fiddled_distance = f64::INFINITY;
        for i in 0..8 {
            let x_even = (i & 4) == 0;
            let y_even = (i & 2) == 0;
            let z_even = (i & 1) == 0;
            let corner = Self::index(
                if x_even { parent_x } else { parent_x + 1 },
                if y_even { parent_y } else { parent_y + 1 },
                if z_even { parent_z } else { parent_z + 1 },
                self.y_size,
            );
            let fiddle = self.fiddle[corner].map(to_float);
            // Summed x, y, z here, unlike BiomeManager's z, y, x.
            let next = square_f64(if x_even { fract_x } else { fract_x - 1.0 } + fiddle[0])
                + square_f64(if y_even { fract_y } else { fract_y - 1.0 } + fiddle[1])
                + square_f64(if z_even { fract_z } else { fract_z - 1.0 } + fiddle[2]);
            if min_fiddled_distance > next {
                min_i = i;
                min_fiddled_distance = next;
            }
        }

        self.noise_biome(
            if (min_i & 4) == 0 {
                parent_x
            } else {
                parent_x + 1
            },
            if (min_i & 2) == 0 {
                parent_y
            } else {
                parent_y + 1
            },
            if (min_i & 1) == 0 {
                parent_z
            } else {
                parent_z + 1
            },
        )
    }

    fn noise_biome(&self, quart_x: usize, quart_y: usize, quart_z: usize) -> u8 {
        self.noise_biomes[Self::index(quart_x, quart_y, quart_z, self.y_size)]
    }

    const fn index(quart_x: usize, quart_y: usize, quart_z: usize, y_size: usize) -> usize {
        (quart_x * SIZE + quart_z) * y_size + quart_y
    }
}

const fn raw_offset(seed: i64, x: i32, y: i32, z: i32) -> [i16; 3] {
    let mix = salt_mix(seed, x as i64);
    let mix = salt_mix(mix, y as i64);
    let mix = salt_mix(mix, z as i64);
    let mix = salt_mix(mix, x as i64);
    let mix = salt_mix(mix, y as i64);
    let mix = salt_mix(mix, z as i64);
    let offset_x = sample(mix);
    let mix = salt_mix(mix, seed);
    let offset_y = sample(mix);
    let mix = salt_mix(mix, seed);
    let offset_z = sample(mix);
    [offset_x, offset_y, offset_z]
}

#[inline]
const fn sample(l: i64) -> i16 {
    ((l >> 24) & 1023) as i16 - 512
}

fn to_float(sample: i16) -> f64 {
    (f64::from(sample) / 1024.0) * 0.9
}

#[inline]
const fn salt_mix(seed: i64, salt: i64) -> i64 {
    let mixed_seed = seed.wrapping_mul(
        seed.wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407),
    );
    mixed_seed.wrapping_add(salt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_biome_distances_match_original_float_order() {
        let chunks = DashMap::with_hasher(FxBuildHasher);
        for seed in [0, -1, i64::MAX] {
            let chunk = ChunkData::empty(-1, 2);
            let mut resolver = CachedChunkBiomeResolver::new(&chunk, &chunks, seed);
            for (i, biome) in resolver.noise_biomes.iter_mut().enumerate() {
                *biome = (i % 251) as u8;
            }
            for x in -16..0 {
                for z in 32..48 {
                    for y in -64..320 {
                        assert_eq!(resolver.get_biome(x, y, z), resolver.resolve_tie(x, y, z));
                    }
                }
            }
            // Eight equidistant corners.
            resolver.fiddle.fill([0; 3]);
            assert_eq!(
                resolver.get_biome(-12, 0, 36),
                resolver.resolve_tie(-12, 0, 36)
            );
        }
    }
}
