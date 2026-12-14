// State machine that represents the different states the game can have
use bevy::prelude::*;

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        // init a global state GameState
        app.init_state::<GameState>();
    }
}

#[derive(States, Default, PartialEq, Eq, Clone, Debug, Hash)]
pub enum GameState {
    #[default]
    LoadingScreen, // loading screen
    MainMenu,     // in the main menu
    SettingsMenu, // in settings

    GameActive, // playing the game
    GameOver,   // game over screen
}
