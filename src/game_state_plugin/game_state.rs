// State machine that represents the different states the game can have
use bevy::prelude::*;

use super::GameStatePlugin;
use super::state_machine::FiniteStateMachine;
use super::state_machine::State as StateTrait;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(game_state_machine())
            .add_systems(Update, tick);
    }
}

fn game_state_machine() -> GameStateMachine {
    let state_machine = FiniteStateMachine::<GameState>::new();

    GameStateMachine(state_machine)
}

// the core resource that is relevant for us
#[derive(Resource, Copy, Clone, Deref, DerefMut)]
pub struct GameStateMachine(pub FiniteStateMachine<GameState>);

#[derive(Default, Clone, Copy, std::fmt::Debug)]
pub enum GameState {
    #[default]
    LoadingScreen, //
    MainMenu,     // in the main menu
    SettingsMenu, // in settings

    GameActive, // playing the game
    GameOver,   // game over screen
}

fn tick(commands: Commands, mut game_state_machine: ResMut<GameStateMachine>) {
    game_state_machine.tick(&mut commands);
}

impl StateTrait for GameState {
    fn on_enter(&self) {
        match self {
            GameState::LoadingScreen => {
                println!("Game loading")
            }
            GameState::MainMenu => {
                println!("Opening main menu")
            }
            _ => {}
        }
    }

    fn on_exit(&self) {
        match self {
            GameState::LoadingScreen => {
                println!("Game finished loading")
            }
            _ => println!("goodbye..."),
        }
    }

    fn on_tick(&self) {
        match self {
            _ => {
                println!("tick")
            }
        }
    }

    fn get_state(&self) -> Self {
        self.clone()
    }
}
