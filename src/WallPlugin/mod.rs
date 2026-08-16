use bevy::prelude::*;
use crate::PhysicsPlugin::Velocity;

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_borders);
    }
}

#[derive(Component, Default)]
#[require(Transform, Sprite)]
pub struct Wall(WallType);

#[derive(Default)]
enum WallType {
    BORDER, // border walls won't move

    #[default]
    STRAY // stray walls may move but don't have to
}

// each wall has a transform to move it around, a sprite to make it visible, and a velocity to
// act physics upon it
fn new_wall(mut commands: Commands) {
    commands.spawn((
        Wall::default(),
        Transform {
            translation: Vec3::ZERO,
            scale: Vec3::ONE,
            ..default()
            },
        Sprite::from_color(Color::srgb(0.3, 0.3, 0.3), Vec2::ONE),
        Velocity(Vec2::ZERO)
    ));
}

const BORDER_THICKNESS: f32 = 30.0; // in pixels
// first vector is translation, second vector is scale
const BORDER_INFO: [[Vec2; 2]; 4] = [
    [Vec2::new(0.0,200.0), Vec2::new(600.0, BORDER_THICKNESS)], // top wall
    [Vec2::new(0.0,-200.0), Vec2::new(600.0, BORDER_THICKNESS)], // bottom wall
    [Vec2::new(-300.0, 0.0), Vec2::new(BORDER_THICKNESS, 400.0)], // left wall
    [Vec2::new(300.0, 0.0), Vec2::new(BORDER_THICKNESS, 400.0)], // right wall
];
const BORDER_COLOUR: Color = Color::BLACK;

fn create_borders(mut commands: Commands) {
    for info_pair in BORDER_INFO.iter() {
        commands.spawn((
            Wall(WallType::BORDER),
            Transform {
                translation: info_pair[0].extend(100.0),
                scale: info_pair[1].extend(1.0),
                ..default()
            },
            Sprite::from_color(BORDER_COLOUR, Vec2::ONE)
        ));
    }
}