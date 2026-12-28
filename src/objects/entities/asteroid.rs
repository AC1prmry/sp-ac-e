use std::any::Any;
use std::ops::Range;
use macroquad::prelude::{Texture2D, screen_height};
use macroquad::rand::gen_range;
use macroquad::texture::load_texture;
use macroquad::window::screen_width;
use crate::objects::entities::{Entity, EntityData};
use crate::objects::{Object, ObjectData, ObjectID, ObjectManager};

pub struct AsteroidManager {
    asteroid_types: AsteroidTypes,
    asteroids: Vec<ObjectID>,
    pub options: AsteroidOptions,
}

impl<'a> AsteroidManager {
    pub async fn new() -> Result<Self, macroquad::Error> {
        Ok(Self {
            asteroid_types: AsteroidTypes::load().await?,
            asteroids: vec![],
            options: AsteroidOptions::default(),
        })
    }

    pub fn update(&mut self, object_manager: &mut ObjectManager) {
        if self.asteroids.len() < self.options.amount as usize {

            let asteroid = Asteroid::new(
                &self.asteroid_types, //types
                (gen_range(0., screen_width()), //position X
                 gen_range(-screen_height(), -(screen_height() / 2.))), //position Y
                 gen_range(self.options.speed.start as f32, self.options.speed.end as f32)); //speed

            let id = object_manager.add_object(asteroid);

            self.asteroids.push(id);
        } else if self.asteroids.len() > self.options.amount as usize {

        }
    }

    fn iter_asteroids<T>(&self, mut asteroid: T) where T: FnMut(Asteroid) {}
}

pub struct AsteroidOptions {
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
    object_data: ObjectData,
    pub dead: bool,
}

impl Asteroid {
    fn new(types: &AsteroidTypes, position: (f32, f32), speed: f32) -> Self {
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
            dead: false,
        }
    }
}


impl Object for Asteroid {
    fn object_data(&mut self) -> &mut ObjectData {
        &mut self.object_data
    }

    fn update(&mut self) {
        if self.dead { return; }

        if (self.object_data.position.1 + self.object_data.size.1) > (screen_height() + 100.) {
            self.dead = true;
        }

        self.object_data.position.1 += self.entity_data.speed;
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Entity for Asteroid {
    fn entity_data(&self) -> &EntityData {
        &self.entity_data
    }
}

