use std::collections::HashMap;
use crate::{block::BlockRegistry, chunk::Chunk};

#[derive(Default)]
pub struct World { pub registry: BlockRegistry, chunks: HashMap<(i32,i32,i32),Chunk> }
impl World {
    pub fn new(registry: BlockRegistry) -> Self { Self { registry, chunks: HashMap::new() } }
    pub fn demo() -> Self {
        let mut w=Self::new(BlockRegistry::vanilla_like());
        let mut c=Chunk::new(); c.fill_demo_terrain(); w.insert_chunk((0,0,0),c); w
    }
    pub fn insert_chunk(&mut self, p:(i32,i32,i32), c:Chunk) { self.chunks.insert(p,c); }
    pub fn chunk_at(&self,x:i32,y:i32,z:i32)->Option<&Chunk> { self.chunks.get(&(x,y,z)) }
    pub fn chunk_count(&self)->usize { self.chunks.len() }
}
