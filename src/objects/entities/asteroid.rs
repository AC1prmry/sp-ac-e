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

    pub fn update(&mut self, obj_mgr: &mut ObjectManager) {
        if self.asteroids.len() < self.options.amount as usize {

            let mut asteroid = Asteroid::new(
                &self.asteroid_types, //types
                (0., 0.),
                 gen_range(self.options.speed.start as f32, self.options.speed.end as f32)); //speed

            asteroid.place_random();

            let id = obj_mgr.add_object(asteroid);

            self.asteroids.push(id);
        } else if self.asteroids.len() > self.options.amount as usize {
            let mut to_delete: Vec<ObjectID> = Vec::new();

            let mut too_much = self.asteroids.len() - self.options.amount as usize;

            self.iter_asteroids(obj_mgr, |obj_id, asteroid| {
                if asteroid.dead {
                    to_delete.push(obj_id);
                    too_much -= 1;
                }

                if too_much <= 0 {
                    return;
                }
            });

            to_delete.iter().for_each(|obj_id| {
                obj_mgr.objects.remove(*obj_id);
            })
        }

        self.iter_asteroids(obj_mgr, |_, asteroid| {
            if asteroid.dead {
                asteroid.place_random();
                asteroid.dead = false;
            }
        })
    }

    fn iter_asteroids<T>(&mut self, obj_mgr: &mut ObjectManager, mut asteroid: T)
    where T: FnMut(ObjectID, &mut Asteroid) {
        self.asteroids.retain(|asteroid_id| {
            match obj_mgr.objects.get_mut(*asteroid_id) {
                Some(obj) => {
                    asteroid(*asteroid_id, obj.as_mut().as_any_mut().downcast_mut::<Asteroid>().unwrap());
                    true
                }
                None => false
            }
        });
    }
}

pub struct AsteroidOptions {
    pub speed: Range<u8>,
    pub amount: u8,
}

impl Default for AsteroidOptions {
    fn default() -> Self {
        Self {
            speed: 4..6,
            amount: 15,
        }
    }
}

struct AsteroidTypes {
    variants: [(u8, Texture2D); 3]
}

impl AsteroidTypes {
    pub async fn load() -> Result<Self, macroquad::Error> {
        let small = load_texture("assets/asteroids/asteroid1.png").await?;
        let medium = load_texture("assets/asteroids/asteroid2.png").await?;
        let big = load_texture("assets/asteroids/asteroid3.png").await?;

        Ok(Self { variants: [(36, small), (46, medium), (58, big)] })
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

    fn place_random(&mut self) {
        self.object_data.position.0 = gen_range(0., screen_width());
        self.object_data.position.1 = gen_range(-screen_height(), -(screen_height() / 4.));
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
}

impl Entity for Asteroid {
    fn entity_data(&self) -> &EntityData {
        &self.entity_data
    }
}

