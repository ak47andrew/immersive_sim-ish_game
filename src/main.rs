mod liquid_puddle;
mod manager;
mod player;
mod traits;

use raylib::prelude::*;

use crate::{
    liquid_puddle::LiquidPuddle, manager::GameobjectManager, player::Player, traits::LiquidType,
};

pub fn rec_from_vectors(pos: Vector2, size: Vector2) -> Rectangle {
    Rectangle::new(pos.x, pos.y, size.x, size.y)
}

fn main() {
    const SCREEN_SIZE: Vector2 = Vector2 { x: 640.0, y: 480.0 };
    let (mut rl, thread) = raylib::init()
        .size(SCREEN_SIZE.x as i32, SCREEN_SIZE.y as i32)
        .title("Immersive Sim-ish game")
        .build();

    let mut manager = GameobjectManager::new();
    let player_startpos = Vector2 { x: 20.0, y: 20.0 };
    manager.add_gameobject(Box::new(Player::new(player_startpos)), 999999);

    manager.add_gameobject(
        Box::new(LiquidPuddle::new(
            LiquidType::Water,
            Vector2::new(-300.0, -300.0),
            50.0,
        )),
        10,
    );

    let mut camera = Camera2D::default();
    camera.zoom = 0.5;
    camera.rotation = 0.0;
    camera.offset = SCREEN_SIZE / Vector2 { x: 2.0, y: 2.0 };
    camera.target = player_startpos;

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();

        manager.broadcast_all(traits::Event::Tick { dt });
        manager.process_events(&mut rl);
        manager.cleanup();

        camera.target = manager.get_object_by_type::<Player>().unwrap().pos;

        let mut d = rl.begin_drawing(&thread);

        d.clear_background(Color::WHITE);

        let mut c = d.begin_mode2D(camera);

        c.draw_rectangle(-700, -700, 1400, 1400, Color::BLACK);
        manager.draw(&mut c);
    }
}
