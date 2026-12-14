use crate::game_state_plugin::*;
use bevy::{prelude::*, ui_widgets::Button};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        // when the state machine for GameState enters main menu, we build the main menu i guess
        app.add_systems(OnEnter(GameState::MainMenu), main_menu);
    }
}

fn main_menu(mut commands: Commands) {
    commands.spawn_scene_list(main_menu_scene());
}

fn main_menu_scene() -> impl SceneList {
    bsn_list! {
        BackgroundColor(Color::srgba_u8(0, 0, 0, 255))
        Node {
            width: Val::Percent(80.),
            height: Val::Percent(80.),
            margin: UiRect::all(Val::Percent(10.))
        }
        Children [
            @title_scene()
            --
            @buttons_scene()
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

fn buttons_scene() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(10.),
        }

        Children [
            #start
            @button_scene("Pl4y")
            --
            @button_scene("3xit")
        ]
    }
}

fn button_scene(txt: &str) -> impl Scene {
    bsn! {
        Button
        Children [
            Text({txt.to_string()} )
        ]
        Node {
            width: Val::Percent(30.),
            height: Val::Percent(100.)
        }
    }
}
