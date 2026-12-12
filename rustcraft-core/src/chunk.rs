use crate::block::BlockId;

pub const CHUNK_SIZE: usize = 16;
const VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;

#[derive(Clone, Debug)]
pub struct Chunk { blocks: Vec<BlockId> }

impl Default for Chunk {
    fn default() -> Self { Self { blocks: vec![0; VOLUME] } }
}
impl Chunk {
    pub fn new() -> Self { Self::default() }
    fn index(x: usize, y: usize, z: usize) -> usize { x + CHUNK_SIZE * (z + CHUNK_SIZE * y) }
    pub fn get(&self, x: usize, y: usize, z: usize) -> BlockId {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE { return 0; }
        self.blocks[Self::index(x, y, z)]
    }
    pub fn set(&mut self, x: usize, y: usize, z: usize, id: BlockId) {
        if x < CHUNK_SIZE && y < CHUNK_SIZE && z < CHUNK_SIZE {
            let i = Self::index(x, y, z); self.blocks[i] = id;
        }
    }
    pub fn fill_demo_terrain(&mut self) {
        for z in 0..CHUNK_SIZE { for x in 0..CHUNK_SIZE {
            let h = 3 + ((x * 13 + z * 7) % 5);
            for y in 0..CHUNK_SIZE {
                let id = if y > h { 0 } else if y == h { 2 } else if y + 2 >= h { 3 } else { 1 };
                self.set(x, y, z, id);
            }
        }}
    }
}
