use macroquad::prelude::{Texture2D, WHITE, draw_texture_ex, DrawTextureParams, Vec2};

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

    fn on_init(&mut self) {}

    fn render(&mut self) {}
}

pub struct ObjectData {
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub image: Texture2D
}

pub struct ObjectManager {
    objects: Vec<Box<dyn Object>>,
}

impl ObjectManager {
    pub async fn new() -> Self {
        ObjectManager {
            objects: vec![],
        }
    }
    
    pub fn add_object<T : Object + 'static>(&mut self, obj: T) {
        let mut obj = Box::new(obj);

        obj.on_init();

        self.objects.push(obj);
    }

    pub fn render(&mut self) {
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
            obj.render();
        });
    }

    pub fn update(&mut self) {
        self.objects.iter_mut().for_each(|obj| { obj.update(); });
    }
}

