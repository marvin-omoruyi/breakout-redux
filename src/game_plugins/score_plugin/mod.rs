use std::ops::Deref;

use bevy::prelude::*;

use crate::game_state_plugin::GameState;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score(100))
            .add_systems(Startup, spawn_scoreboard)
            .add_systems(Startup, update_scoreboard)
            .add_systems(
                Update,
                lose.run_if(|_: Commands, score: Res<Score>| score.is_negative())
                    .run_if(|_: Commands, state: Res<State<GameState>>| {
                        state.get() == &GameState::GameActive
                    }),
            );
    }
}

#[derive(Resource, Deref, DerefMut, Clone, Copy)]
pub struct Score(pub i64);

#[derive(Component, Clone, Copy, Default)]
pub struct ScoreLabel;

#[derive(Event, Deref, DerefMut)]
pub struct ChangeScore(pub i64);

fn spawn_scoreboard(mut commands: Commands) {
    commands.spawn_scene(scoreboard_scene());
}

fn lose(commands: Commands, mut next_state: ResMut<NextState<GameState>>, score: Res<Score>) {
    next_state.set(GameState::GameOver);
}

fn scoreboard_scene() -> impl Scene {
    bsn! {
        TextFont {
            font: bevy::text::FontSourceTemplate::Handle("fonts/midnight-letters/MidnightLetters-Regular.ttf"),
            font_smoothing: bevy::text::FontSmoothing::None
        }
        TextLayout {
            justify: Justify::Center
        }
        ScoreLabel
        Transform {
            scale: Vec3::new(3.0, 3.0, 1.0),
            translation: Vec3::ZERO
        }
        TextColor(Color::BLACK)
        Text2d::new("")
    }
}

fn update_scoreboard(mut commands: Commands) {
    // add an observer for collision events, and import the world params and stuff bc they can hahahaha
    commands.add_observer(
        |change_score: On<ChangeScore>,
         mut score: ResMut<Score>,
         mut score_text2d: Single<&mut Text2d, With<ScoreLabel>>| {
            score.0 += change_score.0;
            println!("Score changed! {:?}", score.0);

            score_text2d.0 = format!("{:?}", score.0);
        },
    );
}
