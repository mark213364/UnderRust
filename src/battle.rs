use macroquad::prelude::*;
pub struct Battle { active: bool, heart: Vec2, phase: f32 }
impl Battle {
    pub fn new() -> Self { Self { active: false, heart: Vec2::ZERO, phase: 0.0 } }
    pub fn toggle(&mut self) { self.active = !self.active; self.heart = Vec2::ZERO; }
    pub fn active(&self) -> bool { self.active }
    pub fn update(&mut self, dt: f32, movement: Vec2) {
        if self.active { self.heart += movement.normalize_or_zero() * 190.0 * dt; self.heart.x = self.heart.x.clamp(-130.0, 130.0); self.heart.y = self.heart.y.clamp(-65.0, 65.0); self.phase += dt; }
    }
    pub fn draw(&self) {
        let c = vec2(screen_width() * 0.5, screen_height() * 0.5);
        draw_rectangle(c.x - 190.0, c.y - 125.0, 380.0, 250.0, BLACK);
        draw_rectangle_lines(c.x - 190.0, c.y - 125.0, 380.0, 250.0, 4.0, WHITE);
        draw_text("BATTLE SANDBOX", c.x - 95.0, c.y - 82.0, 22.0, WHITE);
        draw_rectangle(c.x - 145.0, c.y - 48.0, 290.0, 125.0, Color::from_rgba(18, 18, 28, 255));
        draw_circle(c.x + self.heart.x, c.y + self.heart.y + 14.0, 9.0, RED);
        draw_text("Move the heart • Space to close", c.x - 130.0, c.y + 105.0, 16.0, LIGHTGRAY);
    }
}
