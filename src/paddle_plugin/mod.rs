use crate::collider_plugin::BoxCollider;
use bevy::prelude::*;
pub struct PaddlePlugin;

impl Plugin for PaddlePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_paddle)
            .add_systems(PostUpdate, update_paddle_bounding_box)
            .add_systems(Update, move_paddle);
    }
}

#[derive(Component, Default, Copy, Clone)]
#[require(Transform, Sprite)] // Paddle must be bundled with these components
struct Paddle;

const PADDLE_START_POSITION: Vec2 = Vec2::new(0.0, -200.0);
const PADDLE_SIZE: Vec2 = Vec2::new(100.0, 20.0);
const PADDLE_SPEED: f32 = 300.0;

fn spawn_paddle(mut commands: Commands) {
    commands.spawn((
        Paddle,
        Transform {
            translation: PADDLE_START_POSITION.extend(1.0),
            scale: PADDLE_SIZE.extend(1.0),
            ..default()
        },
        Sprite::from_color(Color::srgb(0.6, 0.3, 0.6), Vec2::ONE),
        BoxCollider(Aabb2d {
            min: PADDLE_START_POSITION - PADDLE_SIZE / 2.0,
            max: PADDLE_START_POSITION + PADDLE_SIZE / 2.0,
        }),
    ));
}

fn paddle_scene() -> impl Scene {
    bsn! {
        Paddle
        Transform {
            translation: {PADDLE_START_POSITION.extend(1.0)},
            scale: {PADDLE_SIZE.extend(1.0)},
        }
        Sprite {
            color: Color::srgba(0.6, 0.3, 0.6, 1.0),
            custom_size: Vec2::ONE
        }
        BoxCollider(Aabb2d {
            min: {PADDLE_START_POSITION - PADDLE_SIZE / 2.0},
            max: {PADDLE_START_POSITION + PADDLE_SIZE / 2.0},
        })
    }
}

fn move_paddle(
    keys: Res<ButtonInput<KeyCode>>,
    mut transform: Single<&mut Transform, With<Paddle>>,
    time: Res<Time>,
) {
    let mut paddle_move_direction: f32 = 0.0;
    let leftwards_keycodes: [KeyCode; 2] = [KeyCode::KeyA, KeyCode::ArrowLeft];
    let rightwards_keycodes: [KeyCode; 2] = [KeyCode::KeyD, KeyCode::ArrowRight];

    if keys.any_pressed(leftwards_keycodes) {
        // if any of the leftward keys are being pressed, lets go left
        paddle_move_direction -= 1.0;
    }

    if keys.any_pressed(rightwards_keycodes) {
        // if any of the rightward keys are being pressed, lets go right
        paddle_move_direction += 1.0;
    }

    if paddle_move_direction == 0.0 {
        return ();
    }

    let true_translation_direction = Vec2::new(paddle_move_direction, 0.0);

    transform.translation +=
        { true_translation_direction * time.delta_secs() * PADDLE_SPEED }.extend(0.0);
}

fn update_paddle_bounding_box(
    collider_query: Single<(&mut BoxCollider, &Transform), With<Paddle>>,
) {
    let (mut collider, transform) = collider_query.into_inner();
    let translation = transform.translation;
    let scale = transform.scale;

    collider.0.min = (translation - scale / 2.0).truncate();
    collider.0.max = (translation + scale / 2.0).truncate();
}
