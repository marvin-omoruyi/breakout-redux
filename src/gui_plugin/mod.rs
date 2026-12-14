use bevy::prelude::*;

pub struct GuiPlugin;

impl Plugin for GuiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, set_up_gui);
    }
}

fn set_up_gui(mut commands: Commands) {
    commands.spawn_scene(fullscreen_scene());
}

fn fullscreen_scene() -> impl Scene {
    bsn! {
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.)
        }
        BackgroundColor(Color::srgba_u8(0, 0, 0, 1))
    }
}
