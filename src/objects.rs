use macroquad::prelude::{draw_texture, Texture2D, WHITE};

pub mod entities;

pub trait Object {
    fn object_data(&self) -> &ObjectData;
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
    pub fn add_object(&mut self, obj: Box<dyn Object>) {
        self.objects.push(obj);
    }

    pub fn render(&self) {
        self.objects.iter().for_each(|obj| {
            let data = obj.object_data();
            draw_texture(&data.image, data.position.0, data.position.1, WHITE);
        });
    }
}

