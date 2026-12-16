mod objects;

use macroquad::prelude::*;
use crate::objects::entities::player::Player;
use crate::objects::ObjectManager;

#[macroquad::main("sp-ac-e")]
async fn main() {
    let mut object_manager = ObjectManager::default();

    match Player::new().await {
        Ok(player) => object_manager.add_object(Box::new(player)),
        Err(err) => error!("{err}"),
    }


    loop {
        object_manager.render();

        next_frame().await;
    }
}
