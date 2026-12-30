use macroquad::prelude::*;
use breakout::graphics::render;
use breakout::config::*;
use breakout::input::*;
use breakout::logic::ball::*;
use breakout::logic::paddle::*;
use macroquad::miniquad::window::screen_size;


#[macroquad::main("breakout")]
async fn main() {
    // set_fullscreen(true);
    let screen_size: (f32, f32) = screen_size();
    let mut input = InputState::default();
    let mut paddle = Paddle::new(pad_initial_pos(screen_size), PAD_SPEED, PAD_DIMENSIONS);
    let mut ball = Ball::new(ball_initial_pos(screen_size), BALL_SPEED, BALL_R);
    loop {
        clear_background(BLACK);
        let frame_time: f32 = get_frame_time();
        let limits: Vec2 = screen_limits();
        input.read_input();
        ball.update(frame_time, limits);
        paddle.update(input.direction, frame_time, limits);
        render::draw_ball(ball.position);
        render::draw_paddle(paddle.position);
        next_frame().await;
    }
}