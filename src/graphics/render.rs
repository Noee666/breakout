use crate::config::*;
use macroquad::prelude::*;

pub fn draw_paddle(position: Vec2) {
    draw_rectangle(position.x, position.y, PAD_W, PAD_H, WHITE);
}
pub fn draw_ball(position: Vec2) {
    draw_circle(position.x, position.y, BALL_R, BLUE);
}