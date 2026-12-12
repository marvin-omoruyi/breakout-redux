use bevy::prelude::*;

mod ball_plugin;
mod collider_plugin;
mod game_state_plugin;
mod healthboard_plugin;
mod paddle_plugin;
mod physics_plugin;
mod wall_plugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(game_state_plugin::GameStatePlugin)
        .insert_resource(ClearColor(Color::srgb(0.85, 0.85, 0.85)))
        .add_systems(Startup, start_up)
        .run();
}

fn start_up(mut commands: Commands) {
    commands.spawn_scene(bsn! {Camera2d});
}
