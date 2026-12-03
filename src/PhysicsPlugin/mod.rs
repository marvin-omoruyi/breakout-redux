// just the basic physics that the game requires
use bevy::prelude::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Update, apply_velocity);
    }
}

#[derive(Component, Deref, DerefMut)]
pub struct Velocity(pub Vec2);

impl Default for Velocity {
    fn default() -> Self {
        Velocity(Vec2::NEG_ONE * 50.0)
    }
}

fn apply_velocity(
    _commands: Commands,
    mut physics_objects_query: Query<(&mut Transform, &Velocity)>,
    time: Res<Time>
) {
    // just basic velocity calculation, with delta time of course
    for (mut transform, velocity) in &mut physics_objects_query {
        transform.translation.x += velocity.x * time.delta_secs();
        transform.translation.y += velocity.y * time.delta_secs();
    }
}