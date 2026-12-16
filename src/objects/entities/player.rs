use macroquad::Error;
use macroquad::texture::load_texture;
use crate::objects::entities::Entity;
use crate::objects::{Object, ObjectData};

pub struct Player {
    object_data: ObjectData
}

impl Object for Player {
    fn object_data(&self) -> &ObjectData {
        &self.object_data
    }
}

impl Entity for Player {}

impl Player {
    pub async fn new() -> Result<Self, Error> {
        let image = load_texture("assets/rocket_1.png").await?;

        Ok(Self {
            object_data: ObjectData {
                position: (0.0, 0.0),
                size: (20., 20.),
                image,
            }
        })
    }
}
