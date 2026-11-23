//! Vanilla chunk meshing: a quad is drawn when its cull face is not hidden by the
//! neighbour, and takes the fixed directional shade of `Direction.getShade`.
use horizon_assets::{bake::ModelQuad, model::Direction};
use horizon_world::registry::BlockStateId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub shade: f32,
}

/// What the mesher needs from the world and the model bake.
pub trait Blocks {
    fn state(&self, x: i32, y: i32, z: i32) -> BlockStateId;
    fn quads(&self, state: BlockStateId) -> &[ModelQuad];
    /// `Block.shouldRenderFace` for `state` against its neighbour in `dir`.
    fn visible(&mut self, state: BlockStateId, neighbor: BlockStateId, dir: Direction) -> bool;
}

/// Unit step toward `dir`.
pub fn normal(dir: Direction) -> [i32; 3] {
    match dir {
        Direction::Down => [0, -1, 0],
        Direction::Up => [0, 1, 0],
        Direction::North => [0, 0, -1],
        Direction::South => [0, 0, 1],
        Direction::West => [-1, 0, 0],
        Direction::East => [1, 0, 0],
    }
}

/// `Direction.getShade` with the vanilla constants.
pub fn shade(dir: Direction) -> f32 {
    match dir {
        Direction::Down => 0.5,
        Direction::Up => 1.0,
        Direction::North | Direction::South => 0.8,
        Direction::West | Direction::East => 0.6,
    }
}

/// Meshes the `size`-cube whose minimum corner is `origin`; quads are 4 vertices each.
pub fn mesh(world: &mut impl Blocks, origin: [i32; 3], size: i32) -> Vec<Vertex> {
    let mut out = Vec::new();
    for x in origin[0]..origin[0] + size {
        for y in origin[1]..origin[1] + size {
            for z in origin[2]..origin[2] + size {
                let state = world.state(x, y, z);
                let quads: Vec<ModelQuad> = world.quads(state).to_vec();
                let mut hidden = [None; 6];
                for q in &quads {
                    if let Some(c) = q.cull {
                        let i = c as usize;
                        let vis = *hidden[i].get_or_insert_with(|| {
                            let n = normal(c);
                            let nb = world.state(x + n[0], y + n[1], z + n[2]);
                            world.visible(state, nb, c)
                        });
                        if !vis {
                            continue;
                        }
                    }
                    let s = if q.shade {
                        shade(q.shade_direction_override.unwrap_or(q.facing))
                    } else {
                        1.0
                    };
                    for i in 0..4 {
                        let p = q.positions[i];
                        out.push(Vertex {
                            pos: [x as f32 + p[0], y as f32 + p[1], z as f32 + p[2]],
                            uv: q.uv[i],
                            shade: s,
                        });
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shade_matches_vanilla() {
        assert_eq!(shade(Direction::Up), 1.0);
        assert_eq!(shade(Direction::Down), 0.5);
        assert_eq!(shade(Direction::North), 0.8);
        assert_eq!(shade(Direction::East), 0.6);
    }
}
