use crate::{ColliderPlugin::BoxCollider};
use bevy::math::bounding::Aabb2d;
use bevy::prelude::*;

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_borders);
    }
}

#[derive(Component)]
#[require(Transform, Sprite, BoxCollider)]
pub struct Wall;

#[derive(Component, Deref, DerefMut)]
pub struct HealthChange(pub i32);

// each wall has a transform to move it around, a sprite to make it visible, and a velocity to
// act physics upon it, and a collider to allow us to se when balls hit the wall

// makes a bounding box from the parameters
fn get_aabb(translation: Vec2, scale: Vec2) -> Aabb2d {
    Aabb2d {
        min: translation - (scale / 2.0),
        max: translation + (scale / 2.0),
    }
}

const ARENA_AREA: Vec2 = Vec2::new(700.0, 500.0); // the inside area of the arena
const BORDER_THICKNESS: f32 = 30.0; // in pixels
const BORDER_COLOUR: Color = Color::srgb(0.1, 0.1, 0.2);

fn create_borders(mut commands: Commands) {
    let half_thickness = BORDER_THICKNESS / 2.0;

    // define top, bottom, left, right walls
    // first Vec2 is translation, second Vec2 is scale

    let top_wall_info: [Vec2; 2] = [
        Vec2::new(0.0, ARENA_AREA.y / 2.0 + half_thickness),
        Vec2::new(ARENA_AREA.x + BORDER_THICKNESS * 2.0, BORDER_THICKNESS),
    ];
    // copying the top wall info basically
    let bottom_wall_info: [Vec2; 2] = [-top_wall_info[0], top_wall_info[1]];

    let left_wall_info: [Vec2; 2] = [
        Vec2::new(ARENA_AREA.x / 2.0 + half_thickness, 0.0),
        Vec2::new(BORDER_THICKNESS, ARENA_AREA.y),
    ];
    let right_wall_info: [Vec2; 2] = [-left_wall_info[0], left_wall_info[1]];

    // now we apply borders for each border
    
    commands.spawn(new_border(top_wall_info)).insert(HealthChange(10));
    commands.spawn(new_border(bottom_wall_info)).insert(HealthChange(-49));
    commands.spawn(new_border(left_wall_info)).insert(HealthChange(2));
    commands.spawn(new_border(right_wall_info)).insert(HealthChange(2));
    
}

fn new_border(wall_info : [Vec2; 2]) -> impl Bundle {
    let translation = wall_info[0];
    let scale = wall_info[1];

    (
        // tells us whether this wall will move or not basically
        Wall,

        // the ransform
        Transform {
            translation: translation.extend(100.0), // z index is 100 so it will be above everything
            scale: scale.extend(1.0),
            ..default()
        },

        // the sprite for this one. just a box with colour
        Sprite::from_color(BORDER_COLOUR, Vec2::ONE),

        // collider with the aabb built in bc its logical
        BoxCollider(get_aabb(translation, scale)),
    )
}
