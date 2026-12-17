use bevy::{input::keyboard::Key, prelude::*};

use crate::game_state_plugin::GameState;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score(0))
            .add_systems(Startup, update_scoreboard_observer)
            .add_systems(OnEnter(GameState::GameActive), spawn_scoreboard)
            .add_systems(OnExit(GameState::GameOver), clean_up)
            // checks if the player has lost (score lower than 0)
            .add_systems(
                Update,
                lose.run_if(|_: Commands, score: Res<Score>| score.is_negative())
                    .run_if(|_: Commands, state: Res<State<GameState>>| {
                        state.get() == &GameState::GameActive
                    }),
            )
            // when they enter the GameState::GameOver enum, tell them to press enter to continue
            .add_systems(OnEnter(GameState::GameOver), spawn_msg)
            // when they press enter, go back to main menu
            .add_systems(
                Update,
                press_enter_for_menu
                    .run_if(|state: Res<State<GameState>>| state.get() == &GameState::GameOver),
            );
    }
}

#[derive(Resource, Deref, DerefMut, Clone, Copy)]
pub struct Score(pub i64);

#[derive(Component, Clone, Copy, Default)]
pub struct ScoreLabel;

#[derive(Event, Deref, DerefMut)]
pub struct ChangeScore(pub i64);

// cleaning up, ready for the next game
fn clean_up(mut commands: Commands, mut score: ResMut<Score>) {
    score.0 = 0;
    commands.despawn_all::<With<Text2d>>();
}

fn press_enter_for_menu(
    _: Commands,
    input: Res<ButtonInput<Key>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if input.just_pressed(Key::Enter) {
        next_state.set(GameState::MainMenu);
    }
}

fn spawn_msg(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        TextFont {
            font: bevy::text::FontSourceTemplate::Handle("fonts/midnight-letters/MidnightLetters-Regular.ttf"),
            font_smoothing: bevy::text::FontSmoothing::None
        }
        TextLayout {
            justify: Justify::Center
        }
        Transform {
            scale: Vec3::new(1.0, 1.0, 1.0),
            translation: Vec3::new(0.0, -100.0, 1.0)
        }
        TextColor(Color::BLACK)
        Text2d::new("PRESS ENTER TO RETURN TO MENU")
    });
}

fn spawn_scoreboard(mut commands: Commands) {
    commands.spawn_scene(scoreboard_scene());
}

fn lose(_: Commands, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::GameOver);
    println!("plr lost")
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
            scale: Vec3::new(4.0, 4.0, 1.0),
            translation: Vec3::ZERO
        }
        TextColor(Color::BLACK)
        Text2d::new("")
    }
}

fn update_scoreboard_observer(mut commands: Commands) {
    // add an observer for collision events, and import the world params and stuff bc they can hahahaha
    commands.add_observer(
        |change_score: On<ChangeScore>,
         mut score: ResMut<Score>,
         mut score_text2d: Single<&mut Text2d, With<ScoreLabel>>| {
            score.0 += change_score.0;
            println!("Score changed! {:?}", score.0);

            // negative score means they lose, but 0 or more means they continue
            if score.0 >= 0 {
                score_text2d.0 = format!("{:?}", score.0);
            } else {
                score_text2d.0 = String::from("YOU LOSE");
            }
        },
    );
}
