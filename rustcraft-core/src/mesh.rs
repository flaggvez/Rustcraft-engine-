use bytemuck::{Pod, Zeroable};
use crate::{block::BlockRegistry, chunk::{Chunk, CHUNK_SIZE}};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

/// CPU mesher: emits only faces exposed inside this chunk.
/// Chunk-border faces are currently treated as exposed; neighbor-chunk culling is future work.
pub fn build_exposed_faces(chunk: &Chunk, registry: &BlockRegistry) -> MeshData {
    let mut out = MeshData::default();
    let faces: [(isize,isize,isize,[[f32;3];4],[f32;3]);6] = [
        (-1,0,0, [[0.,0.,0.],[0.,0.,1.],[0.,1.,1.],[0.,1.,0.]], [0.78,0.78,0.78]),
        ( 1,0,0, [[1.,0.,1.],[1.,0.,0.],[1.,1.,0.],[1.,1.,1.]], [0.78,0.78,0.78]),
        (0,-1,0, [[0.,0.,1.],[0.,0.,0.],[1.,0.,0.],[1.,0.,1.]], [0.52,0.52,0.52]),
        (0, 1,0, [[0.,1.,0.],[0.,1.,1.],[1.,1.,1.],[1.,1.,0.]], [1.0,1.0,1.0]),
        (0,0,-1, [[1.,0.,0.],[0.,0.,0.],[0.,1.,0.],[1.,1.,0.]], [0.68,0.68,0.68]),
        (0,0, 1, [[0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]], [0.68,0.68,0.68]),
    ];
    for y in 0..CHUNK_SIZE { for z in 0..CHUNK_SIZE { for x in 0..CHUNK_SIZE {
        let id = chunk.get(x,y,z);
        let Some(def) = registry.get(id) else { continue };
        if !def.solid { continue; }
        for (dx,dy,dz,corners,shade) in faces {
            let (nx,ny,nz) = (x as isize+dx, y as isize+dy, z as isize+dz);
            let inside = nx>=0 && ny>=0 && nz>=0 && nx<CHUNK_SIZE as isize && ny<CHUNK_SIZE as isize && nz<CHUNK_SIZE as isize;
            if inside && registry.is_solid(chunk.get(nx as usize,ny as usize,nz as usize)) { continue; }
            let base = out.vertices.len() as u32;
            for p in corners {
                out.vertices.push(MeshVertex {
                    position: [p[0]+x as f32, p[1]+y as f32, p[2]+z as f32],
                    color: [def.color[0]*shade[0], def.color[1]*shade[1], def.color[2]*shade[2]],
                });
            }
            out.indices.extend_from_slice(&[base,base+1,base+2, base,base+2,base+3]);
        }
    }}}
    out
}
