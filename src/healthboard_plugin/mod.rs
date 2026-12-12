use bevy::{prelude::*};

use crate::ColliderPlugin::Collision;

pub struct HealthboardPlugin;

impl Plugin for HealthboardPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(Health(100))
            .add_systems(Startup, spawn_healthboard)
            .add_systems(Startup, update_healthboard_event);
    }
}

#[derive(Resource, Deref, DerefMut)]
pub struct Health(pub i32);

#[derive(Component)]
pub struct HealthboardUi;

const HEALTH_COLOUR: Color = Color::srgb(0.8, 0.1, 0.1);

const HEALTHBOARD_FONT_SIZE: FontSize = FontSize::Px(30.0);

fn spawn_healthboard(mut commands: Commands) {
    commands.spawn((
        // ui text component
        Text::new("Score: "),

        // style of text span within a ComputedTextBlock
        TextFont::from_font_size(HEALTHBOARD_FONT_SIZE),

        // defines this as a ui entity
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },

        // define a child element ig
        children! [
            (
                TextSpan::default(),
                TextFont {
                    font_size: FontSize::Px(30.0),
                    ..default()
                },
                TextColor(HEALTH_COLOUR)
            )
        ],
        
        // tag that tells us that this is the Healthboard
        HealthboardUi
    ));
}

fn update_healthboard_event(
    mut commands: Commands,
) {
    // add an observer for collision events, and import the world params and stuff bc they can hahahaha
    commands.add_observer(|
        _: On<Collision>, 
        health: Res<Health>,
        healthboard: Single<Entity, With<HealthboardUi>>,
        mut writer: TextUiWriter
        | {
            println!("hi");
            *writer.text(*healthboard, 1) = health.to_string();
    });
}