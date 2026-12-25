use macroquad::prelude::*;

pub struct World { player: Vec2 }
impl World {
    pub fn new() -> Self { Self { player: vec2(0.0, 0.0) } }
    pub fn update(&mut self, dt: f32, movement: Vec2) {
        self.player += movement.normalize_or_zero() * 180.0 * dt;
        self.player.x = self.player.x.clamp(-280.0, 280.0);
        self.player.y = self.player.y.clamp(-150.0, 150.0);
    }
    pub fn draw(&self) {
        let center = vec2(screen_width() * 0.5, screen_height() * 0.5);
        draw_rectangle(center.x - 330.0, center.y - 190.0, 660.0, 380.0, Color::from_rgba(29, 34, 48, 255));
        for x in 0..=10 { draw_line(center.x - 300.0 + x as f32 * 60.0, center.y - 160.0, center.x - 300.0 + x as f32 * 60.0, center.y + 160.0, 1.0, Color::from_rgba(48, 54, 70, 255)); }
        for y in 0..=5 { draw_line(center.x - 300.0, center.y - 150.0 + y as f32 * 60.0, center.x + 300.0, center.y - 150.0 + y as f32 * 60.0, 1.0, Color::from_rgba(48, 54, 70, 255)); }
        draw_circle(center.x + self.player.x, center.y + self.player.y, 13.0, SKYBLUE);
        draw_circle_lines(center.x + self.player.x, center.y + self.player.y, 16.0, 2.0, WHITE);
    }
}
