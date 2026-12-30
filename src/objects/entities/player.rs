use std::cell::OnceCell;
use macroquad::input::is_key_down;
use macroquad::math::Rect;
use macroquad::miniquad::FilterMode;
use macroquad::prelude::{KeyCode, Texture2D};
use macroquad::texture::load_texture;
use macroquad::window::{screen_height, screen_width};
use crate::animation::Animation;
use crate::objects::entities::{Entity, EntityData};
use crate::objects::{Object, ObjectData};

pub struct Player {
    object_data: ObjectData,
    entity_data: EntityData
}

impl Player {
    pub async fn new() -> Self {
        #[allow(clippy::expect_used)]
        let sprite = load_texture("assets/rocket.png").await
            .expect("Player image needs to exist!");

        let img_dat = sprite.get_texture_data();
        let r1 = Texture2D::from_image(&img_dat.sub_image(Rect::new(0., 0., 30., 53.)));
        r1.set_filter(FilterMode::Nearest);
        
        let mut player = Self {
            object_data: ObjectData {
                position: (0., 0.),
                size: (32. * 2., 38. * 2.),
                image: r1
            },

            entity_data: EntityData {
                health: 5,
                speed: 10.
            }
        };

        let animation = Animation::new(
            &mut player.object_data.image,
            vec![Texture2D::from_image(&img_dat.sub_image(Rect::new(0., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(2. * 30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(3. * 30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(4. * 30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(5. * 30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(6. * 30., 0., 30., 53.))),
                 Texture2D::from_image(&img_dat.sub_image(Rect::new(7. * 30., 0., 30., 53.))),
                ], 500.);

        player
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
}
