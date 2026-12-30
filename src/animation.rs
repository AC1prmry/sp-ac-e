use std::time::Instant;
use macroquad::miniquad::FilterMode;
use macroquad::prelude::Texture2D;

pub struct Animation<'a> {
    pub img_ref: &'a mut Texture2D,
    pub images: Vec<Texture2D>,
    pub speed: f32,
    current_index: usize,
    time_start: Instant
}

impl<'a> Animation<'a> {
    pub fn new(img_ref: &'a mut Texture2D, images: Vec<Texture2D>, speed: f32) -> Self {
        images.iter().for_each(|img| {
            img.set_filter(FilterMode::Nearest)
        });
        
        Self {
            img_ref,
            images,
            speed,
            current_index: 0,
            time_start: Instant::now()
        }
    }

    pub fn update(&mut self) {
        if self.time_start.elapsed() {  }
    }
}