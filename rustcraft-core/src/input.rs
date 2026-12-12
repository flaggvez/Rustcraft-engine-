use glam::Vec2;

/// Estado de entrada independente da UI. A camada Android alimenta estes valores
/// a partir de joystick virtual, área de olhar e botão de pulo.
#[derive(Clone, Debug, Default)]
pub struct TouchControls {
    movement: Vec2,
    look_delta: Vec2,
    jump_pressed: bool,
}
impl TouchControls {
    pub fn set_move(&mut self, x: f32, y: f32) { self.movement = Vec2::new(x,y).clamp(Vec2::splat(-1.0), Vec2::splat(1.0)); }
    pub fn add_look_delta(&mut self, dx: f32, dy: f32) { self.look_delta += Vec2::new(dx,dy); }
    pub fn take_look_delta(&mut self) -> Vec2 { let d=self.look_delta; self.look_delta=Vec2::ZERO; d }
    pub fn set_jump(&mut self, pressed: bool) { self.jump_pressed=pressed; }
    pub fn jump_pressed(&self) -> bool { self.jump_pressed }
    pub fn move_axis(&self) -> Vec2 { self.movement }
}
