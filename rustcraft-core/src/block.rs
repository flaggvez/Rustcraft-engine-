use std::collections::HashMap;

pub type BlockId = u16;

#[derive(Clone, Debug)]
pub struct BlockDefinition {
    pub id: BlockId,
    pub name: &'static str,
    pub solid: bool,
    pub color: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct BlockRegistry {
    definitions: HashMap<BlockId, BlockDefinition>,
}

impl BlockRegistry {
    pub fn vanilla_like() -> Self {
        let mut r = Self::default();
        r.register(BlockDefinition { id: 0, name: "air", solid: false, color: [0.0; 3] });
        r.register(BlockDefinition { id: 1, name: "stone", solid: true, color: [0.48, 0.49, 0.51] });
        r.register(BlockDefinition { id: 2, name: "grass", solid: true, color: [0.30, 0.66, 0.24] });
        r.register(BlockDefinition { id: 3, name: "dirt", solid: true, color: [0.45, 0.29, 0.16] });
        r.register(BlockDefinition { id: 4, name: "wood", solid: true, color: [0.55, 0.36, 0.17] });
        r
    }
    pub fn register(&mut self, block: BlockDefinition) { self.definitions.insert(block.id, block); }
    pub fn get(&self, id: BlockId) -> Option<&BlockDefinition> { self.definitions.get(&id) }
    pub fn is_solid(&self, id: BlockId) -> bool { self.get(id).map(|b| b.solid).unwrap_or(false) }
}
