use bevy::prelude::*;

pub struct ScorePlugin;

impl Plugin for ScorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Score(100))
            .add_systems(Startup, spawn_scoreboard)
            .add_systems(Startup, update_scoreboard);
    }
}

#[derive(Resource, Deref, DerefMut, Clone, Copy)]
pub struct Score(pub i64);

#[derive(Component, Clone, Copy, Default)]
pub struct ScoreUi;

#[derive(Event, Deref, DerefMut)]
pub struct ChangeScore(pub i64);

const SCORE_COLOUR: Color = Color::srgb(0.8, 0.1, 0.1);
const SCOREBOARD_FONT_SIZE: FontSize = FontSize::Px(30.0);

fn spawn_scoreboard(mut commands: Commands) {
    commands.spawn_scene(scoreboard_scene());
}

fn scoreboard_scene() -> impl Scene {
    bsn! {
        Text::new("Score: ")
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(50.),
            height: Val::Percent(10.),
        }
        TextLayout {
            justify: Justify::Center
        }
        TextColor(Color::BLACK)
        Children [
            ScoreUi
            TextColor(Color::BLACK)
            Text::new("")
        ]
    }
}

fn update_scoreboard(mut commands: Commands) {
    // add an observer for collision events, and import the world params and stuff bc they can hahahaha
    commands.add_observer(
        |change_score: On<ChangeScore>,
         mut score: ResMut<Score>,
         scoreboard: Single<Entity, With<ScoreUi>>,
         mut writer: TextUiWriter| {
            println!("Score changed!");

            score.0 += change_score.0;
        },
    );
}
