use crate::config::{
    BALL_R, BALL_SPEED, PAD_SIZE, PAD_SPEED, ball_initial_pos, pad_initial_pos, screen_limits,
};
use crate::graphics::render;
use crate::input::InputState;
use crate::logic::ball::Ball;
use crate::logic::paddle::Paddle;
use macroquad::math::Vec2;
use macroquad::prelude::get_frame_time;

#[derive(Debug, Copy, Clone)]
pub struct Game {
    ball: Ball,
    paddle: Paddle,
    input: InputState,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            ball: Ball::new(ball_initial_pos(), BALL_SPEED, BALL_R),
            paddle: Paddle::new(pad_initial_pos(), PAD_SPEED, PAD_SIZE),
            input: InputState::default(),
        }
    }
}
impl Game {
    pub fn update(&mut self) {
        let frame_time: f32 = get_frame_time();
        let limits: Vec2 = screen_limits();
        (&mut self.input).read_input();
        (&mut self.ball).update(frame_time, limits);
        (&mut self.paddle).update(self.input.direction, frame_time, limits);
        render::draw_ball(self.ball.position, self.ball.radius);
        render::draw_paddle(self.paddle.position, self.paddle.size);
    }
}
