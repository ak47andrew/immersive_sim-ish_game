use std::{any::Any, collections::VecDeque};

use raylib::{RaylibHandle, drawing::RaylibDrawHandle};
use slotmap::{SecondaryMap, SlotMap, new_key_type};

use crate::traits::{Event, Gameobject};

new_key_type! { pub struct ObjId; }

pub struct GameobjectManager {
    gameobjects: SlotMap<ObjId, Option<Box<dyn Gameobject>>>,
    draw_order: SecondaryMap<ObjId, u32>,
    evenets: VecDeque<(ObjId, Event)>,
}

impl GameobjectManager {
    pub fn new() -> Self {
        Self {
            gameobjects: SlotMap::default(),
            evenets: VecDeque::new(),
            draw_order: SecondaryMap::default(),
        }
    }

    pub fn add_gameobject(&mut self, gameobj: Box<dyn Gameobject>, draw_order: u32) {
        let k = self.gameobjects.insert(Some(gameobj));
        self.draw_order.insert(k, draw_order);
    }

    pub fn process_events(&mut self, rl: &mut RaylibHandle) {
        while let Some((id, event)) = self.evenets.pop_front() {
            let Some(mut obj) = self.gameobjects.get_mut(id).and_then(Option::take) else {
                continue;
            };
            if !obj.is_gone() {
                obj.event(rl, event, self);
            }
            let slot = self
                .gameobjects
                .get_mut(id)
                .expect("slot vanished while we were busy plotting");
            assert!(slot.is_none(), "slot was refilled while we weren't looking");
            *slot = Some(obj);
        }
    }

    pub fn cleanup(&mut self) {
        let mut keys = vec![];

        for (key, value) in self.gameobjects.iter() {
            if value.as_deref().unwrap().is_gone() {
                keys.push(key);
            }
        }

        for key in keys {
            self.gameobjects.remove(key);
            self.draw_order.remove(key);
        }
    }

    pub fn draw(&self, d: &mut RaylibDrawHandle) {
        let mut draw_order = self.draw_order.iter().collect::<Vec<_>>();
        draw_order.sort_by(|(_, v1), (_, v2)| {
            if v1 < v2 {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        });
        for (k, _) in &draw_order {
            self.gameobjects[*k].as_deref().unwrap().draw(d);
        }
    }

    pub fn get_object_by_type<T: Gameobject>(&self) -> Option<&T> {
        self.get_objects_by_type::<T>().first().and_then(|x| {
            (self.gameobjects[*x].as_deref().unwrap() as &dyn Any).downcast_ref::<T>()
        })
    }

    pub fn get_objects_by_type<T: Gameobject>(&self) -> Vec<ObjId> {
        self.get_objects_filtered(|z| (z as &dyn Any).is::<T>())
    }

    pub fn get_objects_filtered(
        &self,
        mut filter: impl FnMut(&dyn Gameobject) -> bool,
    ) -> Vec<ObjId> {
        self.gameobjects
            .iter()
            .filter_map(|(id, obj)| obj.as_deref().map(|obj| (id, obj)))
            .filter(|(_, obj)| filter(*obj))
            .map(|(k, _)| k)
            .collect()
    }

    pub fn get_all_objects(&self) -> Vec<ObjId> {
        self.get_objects_filtered(|_| true)
    }

    pub fn get_object_by_key(&self, key: ObjId) -> Option<&dyn Gameobject> {
        self.gameobjects.get(key).map(|x| x.as_deref().unwrap())
    }

    pub fn broadcast_all(&mut self, event: Event) {
        for ind in self.gameobjects.keys() {
            self.evenets.push_back((ind, event));
        }
    }

    pub fn dispatch_event(&mut self, key: ObjId, event: Event) {
        self.evenets.push_back((key, event));
    }
}
