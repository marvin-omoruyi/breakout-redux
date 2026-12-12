use bevy::prelude::*;

mod ball_plugin;
mod collider_plugin;
mod game_state_plugin;
mod paddle_plugin;
mod physics_plugin;
mod score_plugin;
mod wall_plugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(game_state_plugin::GameStatePlugin)
        .add_plugins(ball_plugin::BallPlugin)
        .add_plugins(collider_plugin::ColliderPlugin)
        .add_plugins(paddle_plugin::PaddlePlugin)
        .add_plugins(physics_plugin::PhysicsPlugin)
        .add_plugins(score_plugin::ScorePlugin)
        .add_plugins(wall_plugin::WallPlugin)
        .insert_resource(ClearColor(Color::srgb(0.85, 0.85, 0.85)))
        .add_systems(Startup, start_up)
        .run();
}

fn start_up(mut commands: Commands) {
    commands.spawn_scene(bsn! {Camera2d});
}
