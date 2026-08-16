use crate::Velocity;
use bevy::prelude::*;

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, new_ball);
    }
}

const BALL_SPAWN_POINT: Vec3 = Vec3::new(0., 0., 1.0); // Z component is effectively the Z-index

#[derive(Component)]
struct Ball {
    radius: f32,
    colour: Color,
}

impl Default for Ball {
    fn default() -> Self {
        Ball {
            radius: 12.0,
            colour: Color::WHITE,
        }
    }
}

impl Ball {
    fn change_size(&mut self, new_size: f32) {
        self.radius = new_size;
    }

    fn change_colour(&mut self, new_colour: Color) {
        self.colour = new_colour;
    }
}

// spawn a new ball, with (Ball, Velocity, Transform, Mesh2d, MeshMaterial2d) components
fn new_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>, // mutable resource for Mesh assets (they're all stored here)
    mut materials: ResMut<Assets<ColorMaterial>>, // mutable resource for ColorMaterial assets (all stored here)
) {
    commands.spawn((
        Ball::default(),
        Velocity::default(),
        Transform {
            translation: BALL_SPAWN_POINT,
            scale: Vec2::splat(Ball::default().radius * 2.0).extend(1.0),
            ..default()
        },
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(Ball::default().colour)),
    ));
}
