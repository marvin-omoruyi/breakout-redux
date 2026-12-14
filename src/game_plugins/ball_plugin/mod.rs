use crate::game_state_plugin::GameState;
use crate::physics_plugin::Velocity;
use bevy::prelude::*;

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(spawn_ball_observer)
            .add_systems(Update, update_bounding_circles)
            .add_systems(Update, ball_speedup_system)
            // despawn all balls upon game end
            .add_systems(OnExit(GameState::GameActive), despawn_balls)
            .add_systems(OnEnter(GameState::GameActive), spawn_start_ball);
    }
}

#[derive(Component, Deref, DerefMut, Copy, Clone)]
#[require(Velocity, Transform)]
pub struct Ball {
    pub bounding_circle: BoundingCircle,
}

#[derive(Event, Copy, Clone)]
pub struct SpawnBall {
    pub velocity: Velocity,
    pub transform: Transform,
}

impl Default for Ball {
    fn default() -> Self {
        Ball {
            bounding_circle: BoundingCircle {
                center: Vec2::ZERO,
                circle: Circle::new(1.0),
            },
        }
    }
}

fn despawn_balls(mut commands: Commands) {
    commands.despawn_all::<With<Ball>>();
}

fn spawn_start_ball(mut commands: Commands) {
    commands.trigger(SpawnBall {
        velocity: Velocity::default(),
        transform: Transform::default(),
    });
}

fn spawn_ball_observer(spawn_ball_event: On<SpawnBall>, mut commands: Commands) {
    commands.spawn_scene(ball_scene(
        spawn_ball_event.transform,
        spawn_ball_event.velocity,
    ));
}

fn ball_speedup_system(_: Commands, mut query: Query<&mut Velocity, With<Ball>>) {
    for mut velocity_component in &mut query {
        // max speed is 600 otherwise just too difficult
        if velocity_component.speed < 600.0 {
            velocity_component.speed += 0.02;
        }
    }
}

const BALL_SPAWN_POINT: Vec3 = Vec2::ZERO.extend(1.0); // Z component is effectively the Z-index
const BALL_RADIUS: f32 = 10.0;
const BALL_COLOUR: Color = Color::srgba(0.8, 0.0, 0.0, 1.0);

fn ball_scene(start_transform: Transform, start_velocity: Velocity) -> impl Scene {
    bsn! {
        start_transform
        start_velocity
        Ball{
            bounding_circle: BoundingCircle {
                center: { BALL_SPAWN_POINT.truncate() },
                circle: { Circle::new(BALL_RADIUS)}
            }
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
        ball.bounding_circle.center =
            transform.translation.truncate() + velocity.direction.normalize() * time.delta_secs();
    }
}
