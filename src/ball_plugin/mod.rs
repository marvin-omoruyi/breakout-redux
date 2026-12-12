use crate::PhysicsPlugin::Velocity;
use bevy::{
    prelude::*,
    math::bounding::BoundingCircle
};

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, new_ball)
            .add_systems(Update, update_bounding_circles);
    }
}

#[derive(Component, Deref, DerefMut)]
#[require(Velocity, Transform)]
pub struct Ball(pub BoundingCircle);

const BALL_SPAWN_POINT: Vec3 = Vec3::new(0., 0., 1.0); // Z component is effectively the Z-index
const BALL_RADIUS: f32 = 10.0;
const BALL_COLOUR: Color = Color::srgb(0.8, 0.0, 0.0);

// spawn a new ball, with (Ball, Velocity, Transform, Mesh2d, MeshMaterial2d) components
fn new_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>, // mutable resource for Mesh assets (they're all stored here)
    mut materials: ResMut<Assets<ColorMaterial>>, // mutable resource for ColorMaterial assets (all stored here)
) {
    commands.spawn((
        // the ball has a BoundingCircle attribute, for hitboxing
        Ball( BoundingCircle { center: BALL_SPAWN_POINT.truncate(), circle: Circle::new(BALL_RADIUS) }),

        // velocity is a Vec2
        Velocity(Vec2::NEG_ONE.normalize() * 500.0),

        // just a transform idk
        Transform {
            translation: BALL_SPAWN_POINT,
            scale: Vec2::splat(BALL_RADIUS * 2.0).extend(1.0),
            ..default()
        },

        // meshing and stuff
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(BALL_COLOUR)),
    ));
}

fn update_bounding_circles(mut ball_query: Query<(&mut Ball, &Transform, &Velocity)>, time: Res<Time>) {
    for (mut ball, transform, velocity) in &mut ball_query {
        ball.0.center = transform.translation.truncate() + velocity.0 * time.delta_secs();
    }
}