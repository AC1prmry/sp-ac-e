pub mod player;
mod meteorite;

use crate::objects::Object;

trait Entity: Object {
    fn entity_data(&self) -> &EntityData;
}

pub struct EntityData {
    health: u8,
    speed: f32
}