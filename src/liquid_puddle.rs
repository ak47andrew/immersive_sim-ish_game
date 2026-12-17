use raylib::prelude::*;

use crate::{
    manager::GameobjectManager,
    traits::{Collider, ColliderShape, Event, Gameobject, LiquidType},
};

pub struct LiquidPuddle {
    liquid: LiquidType,
    position: Vector2,
    radius: f32,
    is_enabled: bool,
    collider: Collider,
}

impl LiquidPuddle {
    pub fn new(r#type: LiquidType, position: Vector2, radius: f32) -> Self {
        LiquidPuddle {
            liquid: r#type,
            position,
            radius,
            is_enabled: true,
            collider: Collider::new(position, ColliderShape::Circle { radius }),
        }
    }
}

impl Gameobject for LiquidPuddle {
    fn draw(&self, d: &mut RaylibDrawHandle) {
        d.draw_circle(
            self.position.x as i32,
            self.position.y as i32,
            self.radius,
            Color::LIGHTSKYBLUE,
        );
    }

    fn event(&mut self, _: &mut RaylibHandle, event: Event, manager: &mut GameobjectManager) {
        match event {
            Event::Tick { dt } => {
                // Liquid everyone who's brave enough to step on it

                let mut keys = vec![]; // Reborn [18/12/2026 1:25AM]: Fuck borrow checker
                for key in manager.get_all_objects() {
                    let obj = manager.get_object_by_key(key).unwrap();
                    if let Some(collider) = obj.get_collider() {
                        if self.collider.is_colliding(collider) {
                            // Reborn [18/12/2026 1:22AM]: I decided to split this two so they're more readable IMO
                            keys.push(key);
                        }
                    }
                }

                for key in keys {
                    manager.dispatch_event(
                        key,
                        Event::Liquid {
                            r#type: self.liquid,
                            amount: 100.0 * dt, // Reborn [18/12/2026 1:48AM]: Maybe change 100.0 to something else in the future? Like, the depth of the puddle or whatever?
                        },
                    );
                }
            }
            Event::Liquid {
                r#type: _,
                amount: _,
            } => {
                // Reborn [18/12/2026 2:09AM]: TODO: mixing liquids or something, but it needs more thought and... well, everything else
            }
        }
    }

    fn is_gone(&self) -> bool {
        !self.is_enabled
    }

    fn get_collider(&self) -> Option<Collider> {
        Some(self.collider)
    }
}
