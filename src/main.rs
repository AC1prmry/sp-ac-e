mod objects;

use display_info::DisplayInfo;
use macroquad::miniquad::window::{set_window_position};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use crate::objects::background::Background;
use crate::objects::entities::asteroid::AsteroidManager;
use crate::objects::entities::player::Player;
use crate::objects::ObjectManager;

pub const GAME_WIDTH: i32 = 1000;
pub const GAME_HEIGHT: i32 = 700;

fn config() -> Conf {
    Conf {
        window_width: GAME_WIDTH,
        window_height: GAME_HEIGHT,
        window_title: "sp-AC-e".to_owned(),
        ..Default::default()
    }
}

#[macroquad::main(config)]
async fn main() {
    center_window();

    let mut object_manager = ObjectManager::new();
    let mut asteroid_manager = AsteroidManager::new().await
        .expect("AsteroidManager needs to exist but doesn't.");

    object_manager.add_event_handler(&mut asteroid_manager);
    
    #[allow(clippy::expect_used)]
    let player = Player::new().await;
    let background = Background::new().await;

    object_manager.add_object(background);
    object_manager.add_object(player);

    loop {
        object_manager.render();
        object_manager.update();

        asteroid_manager.update(&mut object_manager);

        next_frame().await;
    }
}

fn center_window() {
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    match DisplayInfo::all() {
        Ok(info) => {
            if let Some(screen) = info.iter().find(|m| { m.is_primary }) {
                println!("{}", screen.width);
                set_window_position(
                    ((screen.width as f32 - screen_width()) / 2.)
                        .round()
                        .max(0.) as u32,
                    ((screen.height as f32 - screen_height()) / 2.)
                        .round()
                        .max(0.) as u32);
            } else {
                error!("Failed to center window. Display not found!");
            }
        },
        Err(err) => { error!("Failed to center window: {}", err); }
    }
}
