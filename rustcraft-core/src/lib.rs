pub mod block;
pub mod camera;
pub mod chunk;
pub mod input;
pub mod mesh;
pub mod renderer;
pub mod world;

pub use block::{BlockId, BlockRegistry};
pub use camera::Camera;
pub use chunk::{Chunk, CHUNK_SIZE};
pub use input::TouchControls;
pub use mesh::{build_exposed_faces, MeshData, MeshVertex};
pub use world::World;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn engine_status() -> String {
    format!("RustCraft Engine {} | voxel + wgpu renderer core", ENGINE_VERSION)
}

#[cfg(feature = "android-jni")]
mod android_jni;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_world_generates_triangle_mesh() {
        let world = World::demo();
        let chunk = world.chunk_at(0, 0, 0).expect("demo chunk");
        let mesh = build_exposed_faces(chunk, &world.registry);
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
    }

    #[test]
    fn touch_controls_produce_movement() {
        let mut controls = TouchControls::default();
        controls.set_move(0.0, 1.0);
        assert!(controls.move_axis().length() > 0.9);
    }
}
