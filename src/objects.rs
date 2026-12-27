use std::any::Any;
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

    fn as_any(&self) -> &dyn Any;
}

pub struct ObjectData {
    pub position: (f32, f32),
    pub size: (f32, f32),
    pub image: Texture2D
}

pub struct ObjectManager<'a> {
    objects: Vec<Box<dyn Object>>,
    event_handler: Vec<Box<&'a mut dyn ObjectManagerEventHandler>>,
}

impl<'a> ObjectManager<'a> {
    pub fn new() -> Self {
        ObjectManager {
            objects: vec![],
            event_handler: vec![],
        }
    }
    
    pub fn add_event_handler(&mut self, event_handler: &'a mut dyn ObjectManagerEventHandler) {
        self.event_handler.push(Box::new(event_handler));
    }
    
    pub fn add_object<T : Object + 'static>(&mut self, obj: T) {
        let mut obj: Box<T> = Box::new(obj);
        obj.on_init();

        self.objects.push(obj);
        self.event_handler.iter_mut().for_each(|handler| {
            handler.on_event_fire(ObjectManagerEvent::ObjectAdded(self.objects.last().unwrap().as_ref()))
        })
        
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

pub enum ObjectManagerEvent<'a> {
    ObjectAdded(&'a dyn Object)
}

pub trait ObjectManagerEventHandler {
    fn on_event_fire(&mut self, event: ObjectManagerEvent);
}

