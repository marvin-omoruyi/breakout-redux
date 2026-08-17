use bevy::prelude::*;
use crate::PhysicsPlugin::{Velocity, Collider};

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

const ARENA_AREA: Vec2 = Vec2::new(700.0, 500.0); // the inside area of the arena
const BORDER_THICKNESS: f32 = 30.0; // in pixels
const BORDER_COLOUR: Color = Color::BLACK;

fn create_borders(mut commands: Commands) {
    let half_thickness = BORDER_THICKNESS / 2.0;

    // define top, bottom, left, right walls
    // first Vec2 is translation, second Vec2 is scale
    let top_wall_info: [Vec2; 2] = [
        Vec2::new(0.0, ARENA_AREA.y / 2.0 + half_thickness),
        Vec2::new(ARENA_AREA.x + BORDER_THICKNESS * 2.0, BORDER_THICKNESS),
        ];
    let bottom_wall_info: [Vec2; 2] = [-top_wall_info[0], top_wall_info[1]];

    let left_wall_info: [Vec2; 2] = [
        Vec2::new(ARENA_AREA.x / 2.0 + half_thickness, 0.0),
        Vec2::new(BORDER_THICKNESS, ARENA_AREA.y),
        ];
    let right_wall_info: [Vec2; 2] = [-left_wall_info[0], left_wall_info[1]];

    let borders = [top_wall_info, bottom_wall_info, left_wall_info, right_wall_info];

    // now we iterate through each border info and spawn a wall
    for border_info in borders.iter() {
        commands.spawn((
            Wall(WallType::BORDER),
            Transform {
                translation: border_info[0].extend(100.0), // z index is 100 so it will be above everything
                scale: border_info[1].extend(1.0),
                ..default()
            },
            Sprite::from_color(BORDER_COLOUR, Vec2::ONE),
            Collider
        ));
    }
}