use std::ops::Range;
use macroquad::prelude::{Texture2D};
use macroquad::rand::gen_range;
use macroquad::texture::load_texture;
use crate::objects::entities::{Entity, EntityData};
use crate::objects::{Object, ObjectData};

struct AsteroidManager<'a> {
    asteroids: Vec<&'a Asteroid>,
    pub options: AsteroidOptions,
}

impl Default for AsteroidManager<'_> {
    fn default() -> Self {
        Self {
            asteroids: vec![],
            options: AsteroidOptions::default(),
        }
    }
}

impl AsteroidManager<'_> {
    pub fn update(&self) {
        if self.asteroids.len() < self.options.amount as usize {

        }
    }

    fn add_asteroid(&mut self, asteroid: &Asteroid) {

    }
}


struct AsteroidOptions {
    pub speed: Range<u8>,
    pub amount: u8,
}

impl Default for AsteroidOptions {
    fn default() -> Self {
        Self {
            speed: 5..11,
            amount: 11,
        }
    }
}

struct AsteroidTypes {
    variants: [(u8, Texture2D); 3]
}

impl AsteroidTypes {
    pub async fn load() -> Result<Self, macroquad::Error> {
        let small = load_texture("assets/asteroids/asteroid1").await?;
        let medium = load_texture("assets/asteroids/asteroid2").await?;
        let big = load_texture("assets/asteroids/asteroid3").await?;

        Ok(Self {
                variants: [(16, small), (26, medium), (38, big)]
            })
    }
}

pub struct Asteroid {
    entity_data: EntityData,
    object_data: ObjectData
}

impl Asteroid {
    async fn new(types: &AsteroidTypes, position: (f32, f32), speed: f32) -> Self {
        let (size, texture) = &types.variants[gen_range(0, 3)];

        Self {
           entity_data: EntityData {
               health: 0,
               speed,
           },
            object_data: ObjectData {
                position,
                size: (*size as f32, *size as f32),
                image: texture.clone(),
            },
        }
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

