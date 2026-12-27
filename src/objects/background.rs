use std::any::Any;
use macroquad::color::WHITE;
use macroquad::math::Vec2;
use macroquad::prelude::{draw_texture_ex, load_texture, DrawTextureParams};
use macroquad::window::{screen_height, screen_width};
use crate::objects::{Object, ObjectData};

pub struct Background {
    object_data: ObjectData,
    buffer_y: f32,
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
            buffer_y: -screen_height(),
            speed: 3.,
        }
    }
}

impl Object for Background {
    fn object_data(&mut self) -> &mut ObjectData {
        &mut self.object_data
    }

    fn update(&mut self) {
        if self.object_data.position.1 > screen_height() {
            self.object_data.position.1 = -screen_height();
        }

        if self.buffer_y > screen_height() {
            self.buffer_y = -screen_height();
        }

        self.object_data.position.1 += self.speed;
        self.buffer_y += self.speed;
    }

    fn render(&mut self) {
        let buffer_y = self.buffer_y;
        let data = self.object_data();
        draw_texture_ex(&data.image, data.position.0, buffer_y, WHITE,
                        DrawTextureParams {
                            dest_size:
                            Option::from(Vec2 {
                                x: data.size.0,
                                y: data.size.1
                            }),
                            ..Default::default()
                        });
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

