use macroquad::prelude::{Texture2D, WHITE, draw_texture_ex, DrawTextureParams, Vec2};
use crate::objects::background::Background;

pub mod entities;
pub mod background;

pub trait Object: Send {
    fn object_data(&mut self) -> &mut ObjectData;

    fn update(&mut self) {}

    fn set_pos(&mut self, x: f32, y: f32) {
        let data = &mut *self.object_data();
        data.position.0 = x;
        data.position.1 = y;
    }
}

pub struct ObjectData {
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub image: Texture2D
}

pub struct ObjectManager {
    objects: Vec<Box<dyn Object>>
    background_tiles: [Background; 2]
}

impl ObjectManager {
    pub async fn new() -> Self {
        let mut background1 = Background::new().await;
        let mut background2 = Background::new().await;
        
        background2.set_pos(0., -background1.object_data().position.1);

        ObjectManager {
            objects: vec![],
            background_tiles: [background1, background2]
        }
    }
    
    pub fn add_object<T : Object + 'static>(&mut self, obj: T) {
        self.objects.push(Box::new(obj));
    }

    pub fn render(&mut self) {
        //Render Background
        for mut b in &self.background_tiles {
            b.object_data().position.1 += b.speed
        }
        
        //Render Objects
        self.objects.iter_mut().for_each(|obj| {
            let data = obj.object_data();
            draw_texture_ex(&data.image, data.position.0, data.position.1, WHITE,
                            DrawTextureParams {
                                dest_size:
                                Option::from(Vec2 {
                                    x: data.size.0,
                                    y: data.size.1
                                }),
                                ..Default::default()
            });
        });
    }

    pub fn update(&mut self) {
        self.objects.iter_mut().for_each(|obj| { obj.update(); });
    }
}

