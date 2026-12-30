use macroquad::math::Vec2;

#[derive(Debug, Copy, Clone)]
pub struct Ball {
    pub position: Vec2,
    pub speed: Vec2,
    pub radius: f32,
}
impl Ball {
    pub fn new(position: Vec2, speed: Vec2, radius: f32) -> Self {
        Self {
            position,
            speed,
            radius,
        }
    }

    pub fn update(&mut self, frame_time: f32, limits: Vec2) {
        let limits: Vec2 = limits - self.radius;
        self.position += self.speed * frame_time;
        self.bounce(limits);
    }

    fn bounce(&mut self, limits: Vec2) {
        let ball_zero = Vec2::ZERO + self.radius;
        self.position = self.position
            .clamp(ball_zero, limits);

        if self.position.x <= ball_zero.x || self.position.x >= limits.x {
            self.speed.x *= -1.0;
        }
        if self.position.y <= ball_zero.y || self.position.y >= limits.y {
            self.speed.y *= -1.0;
        }
    }

}
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::config::BALL_R;

        #[test]
        fn bounces_off_left_wall() {
            let limits = Vec2::new(800.0, 600.0);
            let mut ball = Ball::new(Vec2::new(7.0, 400.0), Vec2::new(-250.0, 0.0), BALL_R);
            ball.update(0.1, limits);
            assert!(ball.position.x.is_sign_positive());
        }
    }
