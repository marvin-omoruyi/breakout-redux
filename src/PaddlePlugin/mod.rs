use bevy::prelude::*;

pub struct PaddlePlugin;

impl Plugin for PaddlePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_paddle)
            .add_systems(Update, move_paddle);
    }
}

#[derive(Component)]
#[require(Transform, Sprite)] // Paddle must be bundled with these components
struct Paddle;

const PADDLE_Y: f32 = -200.0; 
const PADDLE_SIZE: Vec2 = Vec2::new(100.0, 20.0);
const PADDLE_SPEED: f32 = 300.0;

fn spawn_paddle(mut commands: Commands) {
    commands.spawn((
        Paddle,
        Transform {
            translation: Vec2::new(0.0, PADDLE_Y).extend(1.0),
            scale: PADDLE_SIZE.extend(1.0),
            ..default()
        },
        Sprite::from_color(Color::srgb(0.6, 0.3, 0.6), Vec2::ONE)
    ));
}

fn move_paddle(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Paddle>>,
    time: Res<Time>
) {

    let mut paddle_move_direction: f32 = 0.0;
    let leftwards_keycodes: [KeyCode; 2] = [KeyCode::KeyA, KeyCode::ArrowLeft];
    let rightwards_keycodes: [KeyCode; 2] = [KeyCode::KeyD, KeyCode::ArrowRight];

    if keys.any_pressed(leftwards_keycodes) { // if any of the leftward keys are being pressed, lets go left
        paddle_move_direction -= 1.0;
    }

    if keys.any_pressed(rightwards_keycodes) { // if any of the rightward keys are being pressed, lets go right
        paddle_move_direction += 1.0;
    }

    if paddle_move_direction == 0.0 {return ()}

    let true_translation_direction = Vec2::new(paddle_move_direction, 0.0);

    for mut transform in &mut query {
        transform.translation += {true_translation_direction * time.delta_secs() * PADDLE_SPEED}.extend(0.0);
    }
}

