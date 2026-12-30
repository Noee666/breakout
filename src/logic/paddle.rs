use macroquad::math::Vec2;

#[derive(Debug, Copy, Clone)]
pub struct Paddle {
    pub position: Vec2,
    pub speed: Vec2,
    pub dimensions: Vec2,
}
impl Paddle {
    pub fn new(position: Vec2, speed: Vec2, dimensions: Vec2) -> Self{
        Self {
            position,
            speed,
            dimensions,
        }
    }

    pub fn update(&mut self, direction: f32, frame_time: f32, limits: Vec2) {
        let limits: Vec2 = limits - self.dimensions;
        self.position += direction * self.speed * frame_time;
        self.position = self.position.clamp(Vec2::ZERO, limits);
    }
}