use macroquad::prelude::{draw_texture, Texture2D, WHITE, draw_texture_ex, DrawTextureParams, Vec2};

pub mod entities;

pub trait Object: Send {
    fn object_data(&self) -> &ObjectData;

    fn update(&self) {}
}

pub struct ObjectData {
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub image: Texture2D
}

#[derive(Default)]
pub struct ObjectManager {
    objects: Vec<Box<dyn Object>>
}

impl ObjectManager {
    pub fn add_object<T : Object + 'static>(&mut self, obj: T) {
        self.objects.push(Box::new(obj));
    }

    pub fn render(&self) {
        self.objects.iter().for_each(|obj| {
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

    pub fn update(&self) {
        self.objects.iter().for_each(|obj| { obj.update(); });
    }
}

