use crate::game_state_plugin::*;
use bevy::{prelude::*, ui_widgets::Button};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // when the state machine for GameState enters main menu, we build the main menu i guess
        app.add_systems(OnEnter(GameState::MainMenu), menu_toggle_system)
            .add_systems(OnExit(GameState::MainMenu), menu_toggle_system)
            .add_systems(Startup, main_menu);
    }
}

fn main_menu(mut commands: Commands) {
    commands.spawn_scene(ui());
    // some bg music init
    commands.spawn_scene(bsn! {
        PlaybackSettings::LOOP
        AudioPlayer("audio/music/menu_music.mp3")
    });
}

const PRIMARY_COLOUR: Color = Color::srgba(0.3, 0.15, 0.4, 1.);

#[derive(Component, Default, Clone)]
pub struct MainMenuGui;

// this is like a ScreenGui but for Bevy instead of roblox
fn ui() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
        }
        Visibility::Hidden
        MainMenuGui
        Children [
            {main_menu_scene()}
        ]
    }
}

fn main_menu_scene() -> impl SceneList {
    bsn_list! {
        BackgroundColor(PRIMARY_COLOUR)
        Node {
            width: Val::Percent(80.),
            height: Val::Percent(80.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center
        }
        Children [
            @title_scene()
            --
            @buttons_frame_scene()
        ]
    }
}

fn title_scene() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(10.),

            position_type: PositionType::Absolute,
            top: Val::Percent(15.0)

        }
        Text("BREAKOUT REDUX !!!")
        TextFont {
            font_size: FontSize::Vh(10.)
        }
        TextLayout {
            justify: Justify::Center,
        }
    }
}

fn buttons_frame_scene() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(10.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            position_type: PositionType::Absolute,
            column_gap: Val::Percent(5.),

            top: Val::Percent(50.),
        }

        Children [
            @button_scene("pl4y")
            on(|_: On<PointerPress>, mut next_state: ResMut<NextState<GameState>>| {
                next_state.set(GameState::GameActive);
            })
            --
            @button_scene("ex1t")
        ]
    }
}

fn button_scene(txt: &str) -> impl Scene {
    bsn! {
        Button
        Children [
            Text({txt.to_string()})
        ]
        Node {
            width: Val::Percent(30.),
            height: Val::Percent(100.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center
        }
        BackgroundColor(Color::srgb_u8(1, 1, 1))
    }
}

fn menu_toggle_system(
    _: Commands,
    mut visibility_query: Single<&mut Visibility, With<MainMenuGui>>,
) {
    visibility_query.toggle_visible_hidden();
}
