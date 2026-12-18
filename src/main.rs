mod objects;

use display_info::DisplayInfo;
use macroquad::miniquad::window::{set_window_position};
use macroquad::prelude::*;
use crate::objects::background::Background;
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

    let mut object_manager = ObjectManager::new().await;
    
    #[allow(clippy::expect_used)]
    let mut player = Player::new().await;
    player.center();
    
    object_manager.add_object(player);

    loop {
        object_manager.render();
        object_manager.update();

        next_frame().await;
    }
}
