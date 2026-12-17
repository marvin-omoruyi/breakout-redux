use bevy::prelude::*;

use crate::ball_plugin::Ball;
use crate::game_plugins::wall_plugin::{Arena, PulseWall, ResizeArena};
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
pub struct BoxCollider {
    pub bounding_box: Aabb2d,
}

impl Default for BoxCollider {
    fn default() -> Self {
        BoxCollider {
            bounding_box: Aabb2d::new(Vec2::ZERO, Vec2::ONE),
        }
    }
}

#[derive(Event)]
pub struct Collision {
    pub ball: Entity,
    pub wall: Entity,
}

fn collision_register_system(mut commands: Commands) {
    commands.add_observer(
        |collision: On<Collision>, mut commands: Commands, arena: Res<Arena>| {
            println!("collision occured");

            // check if hit the top or bottom wall, and trigger ChangeScore accordingly
            //
            use fastrand::f32_inclusive as rand;

            if Some(collision.wall) == arena.top_wall {
                commands.trigger(ChangeScore(100));
            } else if Some(collision.wall) == arena.bottom_wall {
                commands.trigger(ChangeScore(-600));
            }

            commands.trigger(PulseWall {
                wall: collision.wall,
            });
        },
    );
}

fn check_for_collisions(
    mut commands: Commands,
    mut ball_query: Query<(Entity, &Ball, &mut Velocity)>, // get the entities containing Ball, Velocity
    wall_query: Query<(Entity, Option<&ScoreChange>, &BoxCollider)>, // get the entities containing BoxCollider, ahd HealthChange?
) {
    // Get every (Ball, Velocity) entity
    for (ball_entity, ball, mut ball_velocity) in &mut ball_query {
        let bounding_circle = ball.bounding_circle; // get bounding circle

        // for every Box collider, check whether the ball collides with it
        for (wall_entity, score_change, collider) in wall_query {
            let aabb = collider.bounding_box;
            let collision_face: Option<CollisionFace> =
                get_collision_face(&ball_velocity, &aabb, &bounding_circle);

            // if there was a collision then reflect the ball
            if let Some(face) = collision_face {
                let ball_direction: &mut Vec2 = &mut ball_velocity.direction;

                match face {
                    CollisionFace::Top => {
                        if ball_direction.y > 0.0 {
                            ball_direction.y *= -1.0;
                        }
                    }
                    CollisionFace::Bottom => {
                        if ball_direction.y < 0.0 {
                            ball_direction.y *= -1.0;
                        }
                    }
                    CollisionFace::Left => {
                        if ball_direction.x < 0.0 {
                            ball_direction.x *= -1.0;
                        }
                    }
                    CollisionFace::Right => {
                        if ball_direction.x > 0.0 {
                            ball_direction.x *= -1.0;
                        }
                    }
                }

                let score_change_unwrapped = score_change.unwrap_or(&ScoreChange { value: 0 });
                commands.trigger(Collision {
                    ball: ball_entity,
                    wall: wall_entity,
                });

                break;
            }
        }
    }
}

fn get_collision_face(
    ball_velocity: &Velocity,
    bounding_box: &Aabb2d,
    bounding_circle: &BoundingCircle,
) -> Option<CollisionFace> {
    // if there is no intersection, there is no collision, and therefore no CollisionFace
    if !bounding_box.intersects(bounding_circle) {
        return None;
    }

    let closest_point = bounding_box.closest_point(bounding_circle.center);
    let hit_direction = closest_point - bounding_circle.center();

    // if theyre generally pointing in the opposite direction
    if hit_direction.dot(ball_velocity.direction) <= 0.0 {
        return None;
    }

    let x_magnitude = hit_direction.x.abs();
    let y_magnitude = hit_direction.y.abs();

    let x_is_larger = x_magnitude > y_magnitude;
    let x_is_positive = hit_direction.x > 0.0;
    let y_is_positive = hit_direction.y > 0.0;

    // either left, or right wall
    if x_is_larger {
        if x_is_positive {
            return Some(CollisionFace::Right);
        } else {
            return Some(CollisionFace::Left);
        }
    } else {
        if y_is_positive {
            return Some(CollisionFace::Top);
        } else {
            return Some(CollisionFace::Bottom);
        }
    }
}
