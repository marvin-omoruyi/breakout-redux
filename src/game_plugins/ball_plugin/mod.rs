use crate::physics_plugin::Velocity;
use bevy::{math::NormedVectorSpace, prelude::*};

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, new_ball)
            .add_systems(Update, update_bounding_circles)
            .add_systems(Update, ball_speedup_system);
    }
}

#[derive(Component, Deref, DerefMut, Copy, Clone)]
#[require(Velocity, Transform)]
pub struct Ball(pub BoundingCircle);

impl Default for Ball {
    fn default() -> Self {
        Ball(BoundingCircle {
            center: Vec2::ZERO,
            circle: Circle::new(1.0),
        })
    }
}

// spawn a new ball, with (Ball, Velocity, Transform, Mesh2d, MeshMaterial2d) components
fn new_ball(mut commands: Commands) {
    for x_direction_intensity in 1..3 {
        commands.spawn_scene(ball_scene(Vec2::new(
            0.5 * x_direction_intensity.val_num_f32(),
            1.0,
        )));
    }
}

fn ball_speedup_system(mut commands: Commands, mut query: Query<&mut Velocity, With<Ball>>) {
    for mut velocity_component in &mut query {
        // max speed is 300 otherwise game goes crazy
        if velocity_component.speed < 600.0 {
            velocity_component.speed += 0.02;
        }
    }
}

const BALL_SPAWN_POINT: Vec3 = Vec2::ZERO.extend(1.0); // Z component is effectively the Z-index
const BALL_START_SIZE: Vec3 = Vec2::splat(BALL_RADIUS * 2.0).extend(1.0);
const BALL_RADIUS: f32 = 10.0;
const BALL_COLOUR: Color = Color::srgba(0.8, 0.0, 0.0, 1.0);

fn ball_scene(direction: Vec2) -> impl Scene {
    bsn! {
        Transform {
            scale: BALL_START_SIZE,
            translation: BALL_SPAWN_POINT,
        }
        Ball(BoundingCircle {
            center: { BALL_SPAWN_POINT.truncate() },
            circle: { Circle::new(BALL_RADIUS)}
        })
        Velocity {
            direction: {direction.normalize()}
        }
        Mesh2d(asset_value(Circle::default()))
        MeshMaterial2d<ColorMaterial>(asset_value(ColorMaterial::from_color(BALL_COLOUR)))
    }
}

fn update_bounding_circles(
    mut ball_query: Query<(&mut Ball, &Transform, &Velocity)>,
    time: Res<Time>,
) {
    for (mut ball, transform, velocity) in &mut ball_query {
        ball.0.center =
            transform.translation.truncate() + velocity.direction.normalize() * time.delta_secs();
    }
}
