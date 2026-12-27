use std::any::Any;
use macroquad::input::is_key_down;
use macroquad::miniquad::FilterMode;
use macroquad::prelude::KeyCode;
use macroquad::texture::load_texture;
use macroquad::window::{screen_height, screen_width};
use crate::objects::entities::{Entity, EntityData};
use crate::objects::{Object, ObjectData};

pub struct Player {
    object_data: ObjectData,
    entity_data: EntityData
}

impl Player {
    pub async fn new() -> Self {
        #[allow(clippy::expect_used)]
        let image = load_texture("assets/rocket_1.png").await.expect("Player needs to exist!");
        image.set_filter(FilterMode::Nearest);
        
        Self {
            object_data: ObjectData {
                position: (0., 0.),
                size: (32. * 2., 38. * 2.),
                image
            },

            entity_data: EntityData {
                health: 5,
                speed: 10.
            }
        }
    }

    pub fn center(&mut self) {
        let data = &self.object_data;
        self.set_pos((screen_width() - data.size.0) / 2., screen_height() - data.size.1);
    }
}

impl Entity for Player {
    fn entity_data(&self) -> &EntityData {
        &self.entity_data
    }
}

impl Object for Player {
    fn object_data(&mut self) -> &mut ObjectData {
        &mut self.object_data
    }

    fn update(&mut self) {
        let data = &self.object_data;

        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            self.set_pos(data.position.0 - self.entity_data.speed, data.position.1);
        } else if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            self.set_pos(data.position.0 + self.entity_data.speed, data.position.1);
        }
    }

    fn on_init(&mut self) {
        self.center()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
