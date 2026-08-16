use bevy::{
    math::{bounding::{Aabb2d, BoundingCircle, BoundingVolume, IntersectsVolume}},
    prelude::*,
};

mod BallPlugin;
use BallPlugin::*;

mod PhysicsPlugin;
use PhysicsPlugin::*;

mod WallPlugin;
use WallPlugin::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(PhysicsPlugin)
        .add_plugins(BallPlugin)
        .add_plugins(WallPlugin)

        .add_systems(Startup, set_up) // add set up to start up schedule
        .run();
}

fn set_up(mut commands: Commands) {
    // spawn camera, stardard first action for must bevy projects
    commands.spawn(Camera2d);
}