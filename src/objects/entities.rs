pub mod player;
pub mod asteroid;

use crate::objects::Object;

trait Entity: Object {
    fn entity_data(&self) -> &EntityData;
}

pub struct EntityData {
    health: u8,
    speed: f32
}