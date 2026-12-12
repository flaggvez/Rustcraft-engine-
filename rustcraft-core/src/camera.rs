use glam::{Mat4, Vec3};

#[derive(Clone, Debug)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y_radians: f32,
    pub near: f32,
    pub far: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self { position: Vec3::new(8.0, 11.0, 24.0), yaw: -90.0_f32.to_radians(),
            pitch: -20.0_f32.to_radians(), fov_y_radians: 70.0_f32.to_radians(), near: 0.1, far: 500.0 }
    }
}
impl Camera {
    pub fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.cos()*self.pitch.cos(), self.pitch.sin(), self.yaw.sin()*self.pitch.cos()).normalize()
    }
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let view = Mat4::look_at_rh(self.position, self.position+self.forward(), Vec3::Y);
        let projection = Mat4::perspective_rh(self.fov_y_radians, aspect.max(0.01), self.near, self.far);
        projection * view
    }
    pub fn rotate(&mut self, delta_x: f32, delta_y: f32, sensitivity: f32) {
        self.yaw += delta_x*sensitivity;
        self.pitch = (self.pitch - delta_y*sensitivity).clamp(-1.50, 1.50);
    }
    pub fn move_local(&mut self, x: f32, z: f32, dt: f32, speed: f32) {
        let forward = Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin()).normalize();
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        self.position += (right*x + forward*z) * speed * dt;
    }
}
