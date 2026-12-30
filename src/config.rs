use macroquad::math::Vec2;
use macroquad::window::{screen_height, screen_width};

pub const PAD_W: f32 = 100.0;
pub const PAD_H: f32 = 10.0;
pub const PAD_DIMENSIONS: Vec2 = Vec2::new(PAD_W, PAD_H);
pub const PAD_POS_Y: f32 = 0.9;
pub const PAD_SPEED: Vec2 = Vec2::new(200.0, 0.0);

pub const BALL_R: f32 = 6.0;
pub const BALL_POS_Y: f32 = 4.0 * BALL_R;
pub const BALL_SPEED: Vec2 = Vec2::new(200.0, -250.0);


pub fn pad_initial_pos(screen_size: (f32, f32)) -> Vec2 {
    let (width, height) = screen_size;
    Vec2::new(width / 2.0 - (PAD_W / 2.0), height * PAD_POS_Y)
}
pub fn ball_initial_pos(screen_size: (f32, f32)) -> Vec2 {
    let (width, height) = screen_size;
    Vec2::new(width / 2.0, height * PAD_POS_Y - BALL_POS_Y)
}
pub fn screen_limits() -> Vec2 {
    Vec2::new(screen_width(), screen_height())
}