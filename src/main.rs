use bevy::prelude::*;

mod BallPlugin;
use BallPlugin::*;

mod PhysicsPlugin;
use PhysicsPlugin::*;

mod WallPlugin;
use WallPlugin::*;

mod PaddlePlugin;
use PaddlePlugin::*;

mod ColliderPlugin;
use ColliderPlugin::*;

mod HealthboardPlugin;
use HealthboardPlugin::*;

mod GameStatePlugin;
use GameStatePlugin::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PhysicsPlugin)
        .add_plugins(BallPlugin)
        .add_plugins(WallPlugin)
        .add_plugins(PaddlePlugin)
        .add_plugins(ColliderPlugin)
        .add_plugins(HealthboardPlugin)
        .add_plugins(GameStatePlugin)

        .insert_resource(ClearColor(Color::srgb(0.85, 0.85, 0.85)))

        .add_systems(Startup, set_up) // add set up to start up schedule
        .run();
}

fn set_up(mut commands: Commands) {
    // spawn camera, stardard first action for must bevy projects
    commands.spawn(Camera2d);
}