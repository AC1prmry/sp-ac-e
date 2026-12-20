use macroquad::prelude::{Texture2D};
use macroquad::texture::load_texture;
use crate::objects::entities::{Entity, EntityData};
use crate::objects::{Object, ObjectData};

pub struct AsteroidTypes {
    variants: [(u8, Texture2D); 3]
}

impl AsteroidTypes {
    pub async fn load() -> Result<Self, macroquad::Error> {
        let small = load_texture("assets/asteroids/asteroid1").await?;
        let media = load_texture("assets/asteroids/asteroid2").await?;
        let big = load_texture("assets/asteroids/asteroid3").await?;

        Ok(Self {
                variants: [(sma)]
            })
    }
}

pub struct Asteroid {
    entity_data: EntityData,
    object_data: ObjectData,
}

impl Asteroid {
    const SIZES: Option<[(u8, Texture2D); 3]> = None;

    //const SIZES: [(u8, Texture2D); 3] =

    async fn new(position: (f32, f32)) -> Self {
    }
}


impl Object for Asteroid {
    fn object_data(&mut self) -> &mut ObjectData {
        &mut self.object_data
    }
}

impl Entity for Asteroid {
    fn entity_data(&self) -> &EntityData {
        &self.entity_data
    }
}

