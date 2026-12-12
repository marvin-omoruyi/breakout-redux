use bevy::prelude::*;

use crate::ball_plugin::Ball;
use crate::physics_plugin::Velocity;
use crate::score_plugin::ChangeScore;
use crate::wall_plugin::ScoreChange;

pub struct ColliderPlugin;

impl Plugin for ColliderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, check_for_collisions)
            .add_systems(Startup, collision_register_system);
    }
}
#[derive(Debug)]
enum CollisionFace {
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Component, Clone, Copy)]
pub struct BoxCollider(pub Aabb2d);

impl Default for BoxCollider {
    fn default() -> Self {
        BoxCollider(Aabb2d::new(Vec2::ZERO, Vec2::ONE))
    }
}

#[derive(Event, Deref)]
pub struct Collision(i64);

fn collision_register_system(mut commands: Commands) {
    commands.add_observer(|collision: On<Collision>, mut commands: Commands| {
        commands.trigger(ChangeScore(collision.0));
    });
}

fn check_for_collisions(
    mut commands: Commands,
    mut ball_query: Query<(&Ball, &mut Velocity)>, // get the entities containing Ball, Velocity
    collider_query: Query<(&ScoreChange, &BoxCollider)>, // get the entities containing BoxCollider, ahd HealthChange?
) {
    // go through and get every (Ball, Velocity) entity
    for (ball, mut ball_velocity) in &mut ball_query {
        let bounding_circle = ball; // get bounding circle

        // for every Box collider, check whether the ball collides with it
        for (score_change, collider) in collider_query {
            let aabb = collider.0;
            let collision_face: Option<CollisionFace> = get_collision_face(&aabb, &bounding_circle);

            // if there was a collision then reflect the ball
            if let Some(face) = collision_face {
                match face {
                    CollisionFace::Top => {
                        if ball_velocity.y > 0.0 {
                            ball_velocity.y *= -1.0
                        }
                    }
                    CollisionFace::Bottom => {
                        if ball_velocity.y < 0.0 {
                            ball_velocity.y *= -1.0
                        }
                    }
                    CollisionFace::Left => {
                        if ball_velocity.x < 0.0 {
                            ball_velocity.x *= -1.0
                        }
                    }
                    CollisionFace::Right => {
                        if ball_velocity.x > 0.0 {
                            ball_velocity.x *= -1.0
                        }
                    }
                }

                commands.trigger(Collision(score_change.0));
            }
        }
    }
}

fn get_collision_face(
    bounding_box: &Aabb2d,
    bounding_circle: &BoundingCircle,
) -> Option<CollisionFace> {
    // if there is no intersection, there is no collision, and therefore no CollisionFace
    if !bounding_box.intersects(bounding_circle) {
        return None;
    }

    let closest_point = bounding_box.closest_point(bounding_circle.center);
    let center_to_point = bounding_circle.center - closest_point;

    let x_magnitude = center_to_point.x.abs();
    let y_magnitude = center_to_point.y.abs();

    if x_magnitude > y_magnitude {
        // either left or right
        if center_to_point.x > 0.0 {
            return Some(CollisionFace::Left);
        } else {
            return Some(CollisionFace::Right);
        }
    } else {
        // either top or bottom
        if center_to_point.y > 0.0 {
            return Some(CollisionFace::Bottom);
        } else {
            return Some(CollisionFace::Top);
        }
    }
}
