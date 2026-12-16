use bevy::prelude::*;

use crate::game_state_plugin::GameState;

pub struct GuiPlugin;

impl Plugin for GuiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, set_up_gui)
            .add_systems(OnEnter(GameState::MainMenu), fade_screen_in)
            .add_systems(OnExit(GameState::GameOver), fade_screen_in)
            .insert_resource(TransitionDelay(Timer::from_seconds(
                3.0,
                TimerMode::Repeating,
            )))
            .add_systems(Update, fade_screen_out);
    }
}

#[derive(Resource, Clone, Default, Deref, DerefMut)]
struct TransitionDelay(Timer);

#[derive(Resource, Clone, Default)]
struct ScreenCover;

fn set_up_gui(mut commands: Commands) {
    commands.spawn_scene(screen_cover());
}

// we cant wait during a system, so we must use a timer. tick it every update
fn fade_screen_out(
    mut commands: Commands,
    time: Res<Time>,
    mut delay_timer: ResMut<TransitionDelay>,
    mut query: Single<(&mut Visibility), With<ScreenCover>>,
) {
    if delay_timer.is_finished() == true {
        return ();
    }

    delay_timer.tick(time.delta());

    // set the screen invisible so the plr can see the actual game
    if delay_timer.just_finished() {
        let (mut visibility) = query.into_inner();

        visibility.toggle_visible_hidden();
    }
}

// make the scren opaque
fn fade_screen_in(
    _: Commands,
    mut visibility: Single<(&mut Visibility), With<ScreenCover>>,
    mut delay_timer: ResMut<TransitionDelay>,
) {
    delay_timer.reset();
    visibility.toggle_visible_hidden();
}

fn screen_cover() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
        }
        Visibility::Hidden
        GlobalZIndex(9999)
        BackgroundColor(Color::srgba(0., 0., 0., 1.0))
        ScreenCover
    }
}
