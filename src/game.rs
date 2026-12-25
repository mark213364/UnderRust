use macroquad::prelude::*;
use crate::{battle::Battle, mobile::MobileControls, world::World};

pub struct Game {
    world: World,
    battle: Battle,
    controls: MobileControls,
    elapsed: f32,
    accumulator: f32,
}

impl Game {
    pub fn new() -> Self {
        Self { world: World::new(), battle: Battle::new(), controls: MobileControls::new(), elapsed: 0.0, accumulator: 0.0 }
    }

    pub fn update(&mut self, frame_dt: f32) {
        let dt = frame_dt.clamp(0.0, 0.1);
        self.elapsed += dt;
        self.controls.update();
        self.accumulator += dt;
        const STEP: f32 = 1.0 / 60.0;
        while self.accumulator >= STEP {
            let movement = self.controls.movement();
            self.world.update(STEP, movement);
            if is_key_pressed(KeyCode::Space) || self.controls.action_pressed() {
                self.battle.toggle();
            }
            self.battle.update(STEP, movement);
            self.accumulator -= STEP;
        }
    }

    pub fn draw(&self) {
        clear_background(Color::from_rgba(12, 14, 24, 255));
        self.world.draw();
        if self.battle.active() { self.battle.draw(); }
        self.controls.draw();
        draw_text("UNDERRUST  •  prototype", 18.0, 28.0, 22.0, LIGHTGRAY);
        draw_text("Move: WASD / arrows   •   Space: battle sandbox", 18.0, screen_height() - 18.0, 18.0, GRAY);
    }
}
