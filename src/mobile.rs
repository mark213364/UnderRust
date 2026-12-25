use macroquad::prelude::*;
pub struct MobileControls { movement: Vec2, action: bool }
impl MobileControls {
    pub fn new() -> Self { Self { movement: Vec2::ZERO, action: false } }
    pub fn update(&mut self) {
        let mut v = Vec2::ZERO;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) { v.x -= 1.0; }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) { v.x += 1.0; }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) { v.y -= 1.0; }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) { v.y += 1.0; }
        self.action = is_key_pressed(KeyCode::Enter);
        let (mx, my) = mouse_position();
        if is_mouse_button_down(MouseButton::Left) && mx < screen_width() * 0.42 && my > screen_height() * 0.55 {
            let center = vec2(92.0, screen_height() - 92.0);
            v = (vec2(mx, my) - center).clamp_length_max(1.0);
        }
        self.movement = v;
        for touch in touches() {
            let p = touch.position;
            if p.x < screen_width() * 0.45 && p.y > screen_height() * 0.52 {
                self.movement = (p - vec2(92.0, screen_height() - 92.0)).clamp_length_max(1.0);
            }
            if p.x > screen_width() * 0.78 && p.y > screen_height() * 0.65 && touch.phase == TouchPhase::Started { self.action = true; }
        }
    }
    pub fn movement(&self) -> Vec2 { self.movement }
    pub fn action_pressed(&self) -> bool { self.action }
    pub fn draw(&self) {
        let c = vec2(92.0, screen_height() - 92.0);
        draw_circle_lines(c.x, c.y, 52.0, 3.0, Color::from_rgba(180, 190, 210, 100));
        draw_circle(c.x + self.movement.x * 25.0, c.y + self.movement.y * 25.0, 18.0, Color::from_rgba(150, 170, 200, 100));
        draw_circle_lines(screen_width() - 76.0, screen_height() - 78.0, 34.0, 3.0, Color::from_rgba(220, 220, 230, 150));
        draw_text("A", screen_width() - 84.0, screen_height() - 70.0, 24.0, WHITE);
    }
}
