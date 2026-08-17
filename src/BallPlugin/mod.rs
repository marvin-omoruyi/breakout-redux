use bevy::{
    prelude::*,
    math::bounding::{Aabb2d, BoundingCircle}
};
use crate::PhysicsPlugin::{Velocity, Collider};
use crate::WallPlugin::Wall;

pub struct BallPlugin;

impl Plugin for BallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, new_ball);
    }
}

#[derive(Component)]
#[require(Velocity, Transform)]
struct Ball;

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
        Ball,
        Velocity::default(),
        Transform {
            translation: BALL_SPAWN_POINT,
            scale: Vec2::splat(BALL_RADIUS * 2.0).extend(1.0),
            ..default()
        },
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(BALL_COLOUR)),
    ));
}

enum CollisionFace {
    Top,
    Bottom,
    Left,
    Right
}

fn check_for_collisions(
    mut commands: Commands,
    mut ball_query: Query<(&mut Velocity, &Transform), With<Ball>>,
    collider_wall_query: Query<&Transform, (With<Collider>, With<Wall>)>
) {
    let collider_bounding_boxes: Vec<Aabb2d>;

    for transform in &collider_wall_query {
        let bottom_corner = transform.translation - transform.scale / 2.0;
        let top_corner = transform.translation + transform.scale / 2.0;

        collider_bounding_boxes.push(
            Aabb2d {
                min: bottom_corner.truncate(),
                max: top_corner.truncate()
            }
        );
    }
    for (mut ball_velocity, ball_transform) in &mut ball_query {

        let collision_face: Option<CollisionFace> = get_collision_face(
            
        );
    }
}

fn get_collision_face(bounding_box: Aabb2d, bounding_circle: BoundingCircle) {

}
