use macroquad::prelude::load_texture;
use macroquad::window::{screen_height, screen_width};
use crate::objects::{Object, ObjectData};

pub struct Background {
    object_data: ObjectData,
    pub speed: f32,
}

impl Background {
    pub async fn new() -> Self {
        #[allow(clippy::expect_used)]
        let image = load_texture("assets/starsky.png").await.expect("Background needs to exist");

        Self {
            object_data: ObjectData {
                position: (0.0, 0.0),
                size: (screen_width(), screen_height()),
                image,
            },
            speed: 3.,
        }
    }
}

impl Object for Background {
    fn object_data(&mut self) -> &mut ObjectData {
        &mut self.object_data
    }
}

