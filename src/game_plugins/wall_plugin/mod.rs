use crate::collider_plugin::BoxCollider;
use crate::game_state_plugin::GameState;
use bevy::prelude::*;

pub struct WallPlugin;

impl Plugin for WallPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Arena::default())
            .add_systems(OnEnter(GameState::GameActive), spawn_arena_walls)
            .add_systems(OnExit(GameState::GameOver), despawn_arena_walls)
            .add_systems(Startup, pulse_wall_observer)
            .add_systems(Startup, resize_arena_observer);
    }
}

#[derive(Component, Copy, Clone, Default)]
#[require(Transform, Sprite, BoxCollider)]
pub struct Wall;

#[derive(Component, Deref, DerefMut)]
pub struct ScoreChange {
    pub value: i64,
}

#[derive(Event)]
pub struct PulseWall {
    pub wall: Entity,
}

fn pulse_wall_observer(mut commands: Commands) {
    commands.add_observer(
        |pulse_wall: On<PulseWall>, mut query: Query<(&mut Sprite), With<Wall>>| {
            let wall_result = query.get_mut(pulse_wall.wall);

            // might return nothing if it is despawned or smth
            if wall_result.is_err() {
                return ();
            }

            let mut wall_sprite = wall_result.unwrap();

            use fastrand::f32_inclusive as rand;
            wall_sprite.color = Color::srgb(rand(), rand(), rand());
        },
    );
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

#[derive(Event)]
pub struct ResizeArena {
    arena_size: Vec2,
    wall_thickness: f32,
}

fn resize_arena_observer(mut commands: Commands) {
    commands.add_observer(
        |resize_area_event: On<ResizeArena>,
         mut arena: ResMut<Arena>,
         game_state: Res<State<GameState>>,
         mut wall_query: Query<&mut Transform, With<Wall>>| {
            let arena_area = resize_area_event.arena_size.clone();
            let wall_thickness = resize_area_event.wall_thickness;

            // only resize the walls physically if the game is still active, otherwise no point init
            if game_state.get() != &GameState::GameActive {
                let wall_info = get_wall_info(arena_area, wall_thickness);

                let mut top_wall_transform = wall_query.get_mut(arena.top_wall.unwrap()).unwrap();
                top_wall_transform.translation = wall_info[0][0].extend(100.);
                top_wall_transform.scale = wall_info[0][1].extend(1.);

                let mut bottom_wall_transform =
                    wall_query.get_mut(arena.top_wall.unwrap()).unwrap();
                bottom_wall_transform.translation = wall_info[1][0].extend(100.);
                bottom_wall_transform.scale = wall_info[1][1].extend(1.);

                let mut left_wall_transform = wall_query.get_mut(arena.top_wall.unwrap()).unwrap();
                left_wall_transform.translation = wall_info[2][0].extend(100.);
                left_wall_transform.scale = wall_info[2][1].extend(1.);

                let mut right_wall_transform = wall_query.get_mut(arena.top_wall.unwrap()).unwrap();
                right_wall_transform.translation = wall_info[3][0].extend(100.);
                right_wall_transform.scale = wall_info[3][1].extend(1.);
            }

            arena.area = arena_area;
            arena.wall_thickness = wall_thickness;
        },
    );
}

fn get_wall_info(arena_area: Vec2, wall_thickness: f32) -> Vec<[Vec2; 2]> {
    let half_thickness = wall_thickness / 2.;
    let top_wall_info: [Vec2; 2] = [
        Vec2::new(0.0, arena_area.y / 2.0 + half_thickness),
        Vec2::new(arena_area.x + wall_thickness * 2.0, wall_thickness),
    ];
    // copying the top wall info basically
    let bottom_wall_info: [Vec2; 2] = [-top_wall_info[0], top_wall_info[1]];

    let left_wall_info: [Vec2; 2] = [
        Vec2::new(arena_area.x / 2.0 + half_thickness, 0.0),
        Vec2::new(wall_thickness, arena_area.y),
    ];
    let right_wall_info: [Vec2; 2] = [-left_wall_info[0], left_wall_info[1]];

    return vec![
        top_wall_info,
        bottom_wall_info,
        left_wall_info,
        right_wall_info,
    ];
}

#[derive(Resource)]
pub struct Arena {
    pub area: Vec2,
    pub wall_thickness: f32,
    pub top_wall: Option<Entity>,
    pub bottom_wall: Option<Entity>,
    pub left_wall: Option<Entity>,
    pub right_wall: Option<Entity>,
}

impl Default for Arena {
    fn default() -> Self {
        Arena {
            area: Vec2::new(500.0, 500.0),
            wall_thickness: 30.,
            top_wall: None,
            bottom_wall: None,
            left_wall: None,
            right_wall: None,
        }
    }
}

const WALL_COLOUR: Color = Color::srgb(0.1, 0.1, 0.2);

fn spawn_arena_walls(mut commands: Commands, mut arena: ResMut<Arena>) {
    let wall_thickness = arena.wall_thickness;
    let arena_area = arena.area;

    // define top, bottom, left, right walls
    // first Vec2 is translation, second Vec2 is scale

    let wall_info = get_wall_info(arena_area, wall_thickness);

    let top_wall = commands.spawn_scene(new_border(wall_info[0])).id();
    let bottom_wall = commands.spawn_scene(new_border(wall_info[1])).id();
    let left_wall = commands.spawn_scene(new_border(wall_info[2])).id();
    let right_wall = commands.spawn_scene(new_border(wall_info[3])).id();

    arena.top_wall = Some(top_wall);
    arena.bottom_wall = Some(bottom_wall);
    arena.left_wall = Some(left_wall);
    arena.right_wall = Some(right_wall);
}

fn despawn_arena_walls(mut commands: Commands, mut arena: ResMut<Arena>) {
    commands.despawn_all::<With<Wall>>();

    arena.top_wall = None;
    arena.bottom_wall = None;
    arena.left_wall = None;
    arena.right_wall = None;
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
            color: WALL_COLOUR,
            custom_size: Vec2::ONE
        }
        BoxCollider { bounding_box: get_aabb(translation, scale) }
    }
}
