use std::any::Any;
use macroquad::prelude::{Texture2D, WHITE, draw_texture_ex, DrawTextureParams, Vec2};
use slotmap::{new_key_type, SlotMap};

pub mod entities;
pub mod background;

pub trait Object: Send + ObjectDowncast {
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

pub trait ObjectDowncast {
    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Object + 'static> ObjectDowncast for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

pub struct ObjectData {
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub image: Texture2D
}

new_key_type! {
    pub struct ObjectID;
}

pub struct ObjectManager {
    objects: SlotMap<ObjectID, Box<dyn Object>>
}

impl<'a> ObjectManager {
    pub fn new() -> Self {
        ObjectManager {
            objects: SlotMap::with_key()
        }
    }

    pub fn add_object<T : Object + 'static>(&mut self, obj: T) -> ObjectID {
        let mut obj: Box<T> = Box::new(obj);
        obj.on_init();

        self.objects.insert(obj)
    }

    pub fn render(&mut self) {
        //Render Objects
        self.objects.iter_mut().for_each(|(_, obj)| {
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
        self.objects.iter_mut().for_each(|(_, obj)| { obj.update(); });
    }
}

