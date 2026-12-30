use macroquad::prelude::*;

#[derive(Default, Copy, Clone)]
pub struct InputState {
    pub direction: f32,
}
impl InputState {
    pub fn read_input(&mut self) {
        self.direction = 0.0;

        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.direction -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.direction += 1.0;
        }
    }
}
