use bevy::{prelude::*};

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, splash_screen);
    }
}

enum GameState {
    SPLASH_SCREEN, // display logo
    MAIN_MENU, // in the main menu
    
    GAME_ACTIVE,
    GAME_OVER
}

#[derive(Resource)]
pub struct State(GameState);

fn splash_screen(commands: Commands, asset_server: Res<AssetServer>) { // asset server is a resource

    // load and play a sound when loading the game is done i guess
    // how should I load the game? Use asset server and load everything? (since the game is small anyway??)


}

