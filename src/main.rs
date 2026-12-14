use std::thread::sleep;
use std::time::Duration;

use bevy::prelude::*;

mod game_plugins;
use game_plugins::*;

mod game_state_plugin;
use game_state_plugin::game_state::{GameState, GameStateMachine};

mod gui_plugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(game_state_plugin::GameStatePlugin)
        // ui
        .add_plugins(gui_plugin::GuiPlugin)
        //game plugins
        .add_plugins(ball_plugin::BallPlugin)
        .add_plugins(collider_plugin::ColliderPlugin)
        .add_plugins(paddle_plugin::PaddlePlugin)
        .add_plugins(physics_plugin::PhysicsPlugin)
        .add_plugins(score_plugin::ScorePlugin)
        .add_plugins(wall_plugin::WallPlugin)
        // background colour
        .insert_resource(ClearColor(Color::srgb(0.85, 0.85, 0.75)))
        .add_systems(Startup, start_up)
        .run();
}

fn start_up(mut commands: Commands, mut game_state_machine: ResMut<GameStateMachine>) {
    commands.spawn_scene(bsn! {Camera2d});

    println!("Game is set up");
    sleep(Duration::from_secs(5));
    println!("wait time 0ver");
    // now, we must transition from LoadingScreen to MainMenu
    game_state_machine.transition(GameState::MainMenu);
}
