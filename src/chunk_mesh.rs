//! Generic full-cube section meshing foundation.
//!
//! This deliberately handles only blocks classified as full opaque cubes.
//! Minecraft model JSON, fluids, cutout/translucent geometry, UVs, lighting,
//! AO, and vanilla parity are future stages.

use crate::world::{BlockSectionSnapshot, BlockStateId};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Face {
    West,
    East,
    Down,
    Up,
    North,
    South,
}

const FACES: [Face; 6] = [
    Face::West,
    Face::East,
    Face::Down,
    Face::Up,
    Face::North,
    Face::South,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MeshVertex {
    /// Section-local integer coordinates, including boundary coordinate 16.
    pub position: [u8; 3],
    pub block_state: BlockStateId,
    pub face: Face,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SectionMesh {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

impl SectionMesh {
    pub fn quad_count(&self) -> usize {
        self.vertices.len() / 4
    }
}

#[derive(Clone, Debug, Default)]
pub struct SectionNeighbors {
    pub west: Option<BlockSectionSnapshot>,
    pub east: Option<BlockSectionSnapshot>,
    pub down: Option<BlockSectionSnapshot>,
    pub up: Option<BlockSectionSnapshot>,
    pub north: Option<BlockSectionSnapshot>,
    pub south: Option<BlockSectionSnapshot>,
}

/// Builds visible faces for full opaque cubes in one 16³ section.
///
/// Unknown neighbor sections are treated as open, so boundary faces remain
/// visible until neighbor data is available. A supplied neighbor culls a face
/// only when its sampled state is also classified as a full opaque cube.
pub fn build_section_mesh(
    center: &BlockSectionSnapshot,
    neighbors: &SectionNeighbors,
    is_full_opaque_cube: impl Fn(BlockStateId) -> bool,
) -> SectionMesh {
    let mut mesh = SectionMesh::default();

    if is_full_opaque_cube(center.default_state()) {
        for index in 0..4096 {
            if let Some(state) = center.get_index(index) {
                append_block_faces(
                    &mut mesh,
                    center,
                    neighbors,
                    index,
                    state,
                    &is_full_opaque_cube,
                );
            }
        }
    } else {
        center.for_each_non_default(|index, state| {
            append_block_faces(
                &mut mesh,
                center,
                neighbors,
                index as usize,
                state,
                &is_full_opaque_cube,
            );
        });
    }

    mesh
}

fn append_block_faces(
    mesh: &mut SectionMesh,
    center: &BlockSectionSnapshot,
    neighbors: &SectionNeighbors,
    index: usize,
    state: BlockStateId,
    is_full_opaque_cube: &impl Fn(BlockStateId) -> bool,
) {
    if !is_full_opaque_cube(state) {
        return;
    }

    let x = (index & 15) as u8;
    let z = ((index >> 4) & 15) as u8;
    let y = ((index >> 8) & 15) as u8;

    for face in FACES {
        if sample_face_neighbor(center, neighbors, face, x, y, z).is_some_and(is_full_opaque_cube) {
            continue;
        }
        append_quad(mesh, state, face, x, y, z);
    }
}

fn sample_face_neighbor(
    center: &BlockSectionSnapshot,
    neighbors: &SectionNeighbors,
    face: Face,
    x: u8,
    y: u8,
    z: u8,
) -> Option<BlockStateId> {
    match face {
        Face::West if x == 0 => neighbors.west.as_ref()?.get_local(15, y, z),
        Face::East if x == 15 => neighbors.east.as_ref()?.get_local(0, y, z),
        Face::Down if y == 0 => neighbors.down.as_ref()?.get_local(x, 15, z),
        Face::Up if y == 15 => neighbors.up.as_ref()?.get_local(x, 0, z),
        Face::North if z == 0 => neighbors.north.as_ref()?.get_local(x, y, 15),
        Face::South if z == 15 => neighbors.south.as_ref()?.get_local(x, y, 0),
        Face::West => center.get_local(x - 1, y, z),
        Face::East => center.get_local(x + 1, y, z),
        Face::Down => center.get_local(x, y - 1, z),
        Face::Up => center.get_local(x, y + 1, z),
        Face::North => center.get_local(x, y, z - 1),
        Face::South => center.get_local(x, y, z + 1),
    }
}

fn append_quad(mesh: &mut SectionMesh, state: BlockStateId, face: Face, x: u8, y: u8, z: u8) {
    let vertices = face_vertices(face, x, y, z);
    let base = mesh.vertices.len() as u32;
    mesh.vertices.extend(vertices.map(|position| MeshVertex {
        position,
        block_state: state,
        face,
    }));
    mesh.indices
        .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

fn face_vertices(face: Face, x: u8, y: u8, z: u8) -> [[u8; 3]; 4] {
    let x1 = x + 1;
    let y1 = y + 1;
    let z1 = z + 1;
    match face {
        // Winding is outward-facing for a right-handed local coordinate space.
        Face::West => [[x, y, z], [x, y, z1], [x, y1, z1], [x, y1, z]],
        Face::East => [[x1, y, z], [x1, y1, z], [x1, y1, z1], [x1, y, z1]],
        Face::Down => [[x, y, z], [x1, y, z], [x1, y, z1], [x, y, z1]],
        Face::Up => [[x, y1, z], [x, y1, z1], [x1, y1, z1], [x1, y1, z]],
        Face::North => [[x, y, z], [x, y1, z], [x1, y1, z], [x1, y, z]],
        Face::South => [[x, y, z1], [x1, y, z1], [x1, y1, z1], [x, y1, z1]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockPos, ChunkPos, World, WorldEvent};

    const AIR: BlockStateId = BlockStateId(0);
    const SOLID: BlockStateId = BlockStateId(1);

    fn loaded_world(positions: &[ChunkPos], default_state: BlockStateId) -> World {
        let mut world = World::new();
        for &position in positions {
            world.apply(WorldEvent::ChunkLoaded {
                position,
                default_state,
            });
        }
        world
    }

    fn snapshot(world: &World, position: ChunkPos, section_y: i32) -> BlockSectionSnapshot {
        world.section_snapshot(position, section_y).unwrap()
    }

    fn opaque(state: BlockStateId) -> bool {
        state == SOLID
    }

    #[test]
    fn isolated_cube_produces_six_quads() {
        let chunk = ChunkPos::new(0, 0);
        let mut world = loaded_world(&[chunk], AIR);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(4, 5, 6),
            state: SOLID,
        });
        let mesh = build_section_mesh(
            &snapshot(&world, chunk, 0),
            &SectionNeighbors::default(),
            opaque,
        );
        assert_eq!(mesh.quad_count(), 6);
        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
        assert!(
            FACES
                .iter()
                .all(|face| mesh.vertices.iter().any(|v| v.face == *face))
        );
    }

    #[test]
    fn adjacent_cubes_cull_the_shared_face() {
        let chunk = ChunkPos::new(0, 0);
        let mut world = loaded_world(&[chunk], AIR);
        for x in [4, 5] {
            world.apply(WorldEvent::BlockSet {
                position: BlockPos::new(x, 5, 6),
                state: SOLID,
            });
        }
        let mesh = build_section_mesh(
            &snapshot(&world, chunk, 0),
            &SectionNeighbors::default(),
            opaque,
        );
        assert_eq!(mesh.quad_count(), 10);
        assert_eq!(mesh.indices.len(), 60);
    }

    #[test]
    fn missing_neighbor_keeps_boundary_face_and_loaded_neighbor_culls_it() {
        let center_pos = ChunkPos::new(0, 0);
        let west_pos = ChunkPos::new(-1, 0);
        let mut world = loaded_world(&[center_pos, west_pos], AIR);
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(0, 0, 0),
            state: SOLID,
        });
        world.apply(WorldEvent::BlockSet {
            position: BlockPos::new(-1, 0, 0),
            state: SOLID,
        });
        let center = snapshot(&world, center_pos, 0);
        let mesh_without_neighbor =
            build_section_mesh(&center, &SectionNeighbors::default(), opaque);
        assert_eq!(mesh_without_neighbor.quad_count(), 6);

        let neighbors = SectionNeighbors {
            west: Some(snapshot(&world, west_pos, 0)),
            ..SectionNeighbors::default()
        };
        let mesh_with_neighbor = build_section_mesh(&center, &neighbors, opaque);
        assert_eq!(mesh_with_neighbor.quad_count(), 5);
        assert!(
            !mesh_with_neighbor
                .vertices
                .iter()
                .any(|vertex| vertex.face == Face::West)
        );
    }

    #[test]
    fn full_default_solid_section_meshes_only_outer_faces() {
        let chunk = ChunkPos::new(0, 0);
        let world = loaded_world(&[chunk], SOLID);
        let mesh = build_section_mesh(
            &snapshot(&world, chunk, 0),
            &SectionNeighbors::default(),
            opaque,
        );
        assert_eq!(mesh.quad_count(), 6 * 16 * 16);
        assert_eq!(mesh.vertices.len(), 6 * 16 * 16 * 4);
    }
}
