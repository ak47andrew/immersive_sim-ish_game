use std::any::Any;

use raylib::prelude::*;

use crate::manager::GameobjectManager;
use crate::rec_from_vectors;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LiquidType {
    Water,
    // Mixed {
    //     types: Vec<LiquidType>,
    //     fractions: Vec<f32>,
    // },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// Called each frame
    Tick { dt: f32 },
    /// If target stepped on a liquid or liquid was poured onto him, etc. Amount is giving in ml
    Liquid { r#type: LiquidType, amount: f32 },
}

// --- Gameobject trait ---

pub trait Gameobject: Any {
    fn draw(&self, d: &mut RaylibDrawHandle);
    fn event(&mut self, rl: &mut RaylibHandle, event: Event, manager: &mut GameobjectManager);
    fn is_gone(&self) -> bool;
    fn get_collider(&self) -> Option<Collider> {
        None
    }
}

// --- Collider types ---

#[derive(Debug, Clone, Copy)]
pub enum ColliderShape {
    Circle { radius: f32 },
    Rectange { size: Vector2 },
}

#[derive(Debug, Clone, Copy)]
pub struct Collider {
    position: Vector2,
    shape: ColliderShape,
}

impl Collider {
    pub fn new(position: Vector2, shape: ColliderShape) -> Self {
        Self { position, shape }
    }

    pub fn is_colliding(&self, other: Collider) -> bool {
        match (self.shape, other.shape) {
            (ColliderShape::Circle { radius: r1 }, ColliderShape::Circle { radius: r2 }) => {
                self.position.distance(other.position) <= r1 + r2
            }
            (ColliderShape::Rectange { size: s }, ColliderShape::Circle { radius: r }) => {
                let rec = rec_from_vectors(self.position, s);
                rec.check_collision_circle_rec(other.position, r)
            }
            (ColliderShape::Circle { radius: r }, ColliderShape::Rectange { size: s }) => {
                let rec = rec_from_vectors(self.position, s);
                rec.check_collision_circle_rec(other.position, r)
            }
            (ColliderShape::Rectange { size: s1 }, ColliderShape::Rectange { size: s2 }) => {
                let rec1 = rec_from_vectors(self.position, s1);
                let rec2 = rec_from_vectors(other.position, s2);
                rec1.check_collision_recs(rec2)
            }
        }
    }
}
