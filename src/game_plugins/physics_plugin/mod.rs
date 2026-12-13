// just the basic physics that the game requires
use bevy::prelude::*;

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, velocity_system);
    }
}

#[derive(Component, Copy, Clone)]
pub struct Velocity {
    pub speed: f32,
    pub direction: Vec2,
}

impl Default for Velocity {
    fn default() -> Self {
        Velocity {
            speed: 250.0,
            direction: Vec2::new(1.0, 1.0).normalize(),
        }
    }
}

//
fn velocity_system(
    _commands: Commands,
    mut physics_objects_query: Query<(&mut Transform, &Velocity)>,
    time: Res<Time>,
) {
    // just basic velocity calculation, with delta time of course
    for (mut transform, velocity) in &mut physics_objects_query {
        let direction = velocity.direction;
        let speed = velocity.speed;
        transform.translation.x += direction.x * speed * time.delta_secs();
        transform.translation.y += direction.y * speed * time.delta_secs();
    }
}
