use std::time::Duration;

// State machine that represents the different states the game can have
use bevy::prelude::*;

use super::GameStatePlugin;
use super::state_machine::FiniteStateMachine;
use super::state_machine::State as StateTrait;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, game_states);
    }
}

fn game_states(mut commands: Commands) {
    let mut state_machine = FiniteStateMachine::<GameState>::new();

    commands.insert_resource::<FiniteStateMachine<GameState>>(state_machine);

    std::thread::sleep(Duration::from_secs(5));
    state_machine.transition(GameState::MainMenu);
}

#[derive(Default, Clone, Copy, std::fmt::Debug)]
enum GameState {
    #[default]
    LoadingScreen, //
    MainMenu,     // in the main menu
    SettingsMenu, // in settings

    GameActive, // playing the game
    GameOver,   // game over screen
}

impl StateTrait for GameState {
    fn on_enter(&self) {
        match self {
            GameState::LoadingScreen => {
                println!("Game loading")
            }
            _ => println!("hello..."),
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
            GameState::LoadingScreen => {
                println!("step...")
            }
            _ => println!("stepped..."),
        }
    }

    fn get_state(&self) -> Self {
        self.clone()
    }
}
