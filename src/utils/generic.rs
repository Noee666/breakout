use macroquad::math::Vec2;
use crate::logic::movement::{Direction, Transform2D};

pub const PIXELS_PER_UNIT: f32 = 48.0;

pub const PAD_W: f32 = 100.0;
pub const PAD_H: f32 = 10.0;
pub const BALL_R: f32 = 6.0;
pub const PAD_Y_POS: f32 = 0.9;
pub const BALL_Y_POS: f32 = 4.0 * BALL_R;


pub fn pad_initial_pos(screen_size: (f32, f32)) -> Transform2D {
    let (width, height) = screen_size;
    Transform2D {
        position: Vec2::new(width / 2.0 - (PAD_W / 2.0), height * PAD_Y_POS),
        direction: Direction::Left,
    }
}

pub fn ball_initial_pos(screen_size: (f32, f32)) -> Transform2D {
    let (width, height) = screen_size;
    Transform2D {
        position: Vec2::new(width / 2.0, height * PAD_Y_POS - BALL_Y_POS),
        direction: Direction::Left,
    }
}
// const PADDLE_INITIAL_POS = width / 2.0 - (PAD_W / 2.0), height * PAD_Y_POS;
// const BALL_INITIAL_POS = width / 2.0, height * PAD_Y_POS - 4.0 * BALL_R;