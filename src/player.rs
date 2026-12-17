use crate::rec_from_vectors;
use raylib::prelude::*;

use crate::{
    manager::GameobjectManager,
    traits::{Event, Gameobject},
};

const SIZE: Vector2 = Vector2 { x: 60.0, y: 30.0 };
const SPEED: f32 = 700.0;
const TURN_SPEED: f32 = 720.0;

pub struct Player {
    pub pos: Vector2,
    pub rotation: f32,
}

impl Player {
    pub fn new(pos: Vector2) -> Self {
        Player { pos, rotation: 0.0 }
    }
}

impl Gameobject for Player {
    fn draw(&self, d: &mut RaylibDrawHandle) {
        let half_size: Vector2 = SIZE / Vector2 { x: 2.0, y: 2.0 };
        d.draw_rectangle_pro(
            rec_from_vectors(self.pos, SIZE),
            half_size,
            self.rotation,
            Color::RED,
        );
    }

    fn event(&mut self, rl: &mut RaylibHandle, event: Event, _: &mut GameobjectManager) {
        match event {
            Event::Tick { dt } => {
                let mut dir = Vector2::zero();

                if rl.is_key_down(KeyboardKey::KEY_W) {
                    dir.y -= 1.0;
                }
                if rl.is_key_down(KeyboardKey::KEY_S) {
                    dir.y += 1.0;
                }

                if rl.is_key_down(KeyboardKey::KEY_A) {
                    dir.x -= 1.0;
                }
                if rl.is_key_down(KeyboardKey::KEY_D) {
                    dir.x += 1.0;
                }

                if dir.length_sqr() > 0.0 {
                    dir = dir.normalize();
                    self.pos += dir * SPEED * dt;

                    let target_rotation = 90.0 + dir.y.atan2(dir.x).to_degrees();

                    let diff = (target_rotation - self.rotation + 180.0).rem_euclid(360.0) - 180.0;

                    let max_step = TURN_SPEED * dt; // Maximum degrees we can turn this frame

                    if diff.abs() <= max_step {
                        self.rotation = target_rotation;
                    } else {
                        self.rotation += diff.signum() * max_step;
                    }
                }
            }
            Event::Liquid {
                r#type: _,
                amount: _,
            } => {
                // Reborn [18/12/2026 2:20AM]: TODO: make him wet~
            }
        }
    }

    fn is_gone(&self) -> bool {
        false
    }
}
