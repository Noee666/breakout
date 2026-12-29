use macroquad::math::{clamp, Vec2};
use crate::utils::generic::PIXELS_PER_UNIT;

#[derive(Debug, Copy, Clone)]
pub enum Direction {
    Left,
    Right
}

#[derive(Debug, Copy, Clone)]
pub struct Transform2D {
    pub position: Vec2,
    pub direction: Direction,
}

#[derive(Debug, Copy, Clone)]
pub struct MovementConfig {
    pub max_speed: f32,
    pub acceleration: f32,
    pub deceleration: f32,
    pub turn_acceleration: f32,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            max_speed: 6.5,
            acceleration: 28.0,
            deceleration: 36.0,
            turn_acceleration: 55.0,
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct MovementEngine {
    pub transform: Transform2D,
    pub velocity_x: f32,
    pub config: MovementConfig,
}

impl MovementEngine {
    pub fn new(transform: Transform2D, config: MovementConfig) -> Self{
        Self {
            transform,
            velocity_x: 0.0,
            config,
        }
    }

    pub fn update(&mut self, move_x: f32, frame_time: f32, edge: f32) {
        self.velocity_x = move_x * (self.config.max_speed * PIXELS_PER_UNIT);
        self.transform.position.x = clamp(self.transform.position.x + self.velocity_x * frame_time, 0.0, edge)
    }
}