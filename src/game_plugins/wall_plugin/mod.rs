use crate::collider_plugin::BoxCollider;
use bevy::prelude::*;

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_borders);
    }
}

#[derive(Component, Copy, Clone, Default)]
#[require(Transform, Sprite, BoxCollider)]
pub struct Wall;

#[derive(Component, Deref, DerefMut)]
pub struct ScoreChange {
    pub value: i64,
}

// each wall has a transform to move it around, a sprite to make it visible, and a velocity to
// act physics upon it, and a collider to allow us to se when balls hit the wall

// makes a bounding box from the parameters
fn get_aabb(translation: Vec2, scale: Vec2) -> Aabb2d {
    Aabb2d {
        min: translation - (scale / 2.0),
        max: translation + (scale / 2.0),
    }
}

const ARENA_AREA: Vec2 = Vec2::new(500.0, 500.0); // the inside area of the arena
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

    commands
        .spawn_scene(new_border(top_wall_info))
        .insert(ScoreChange { value: 100 });
    commands
        .spawn_scene(new_border(bottom_wall_info))
        .insert(ScoreChange { value: -800 });
    commands
        .spawn_scene(new_border(left_wall_info))
        .insert(ScoreChange { value: 3 });
    commands
        .spawn_scene(new_border(right_wall_info))
        .insert(ScoreChange { value: 3 });
}

fn new_border(wall_info: [Vec2; 2]) -> impl Scene {
    let translation = wall_info[0];
    let scale = wall_info[1];

    wall_scene(translation, scale)
}

fn wall_scene(translation: Vec2, scale: Vec2) -> impl Scene {
    bsn! {
        Wall
        Transform {
            translation: {translation.extend(100.0)}, // z index is 100 so it will be above everything
            scale: {scale.extend(1.0)},
        }
        Sprite {
            color: BORDER_COLOUR,
            custom_size: Vec2::ONE
        }
        BoxCollider { bounding_box: get_aabb(translation, scale) }
    }
}
