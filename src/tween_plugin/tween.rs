// stores the different types of tweens

// 3 types: Tween<C, V> for component to field directly (for fields that implement Ease)
//          SuperTween<C, V> for custom getter + setters (useful for enums where some types implement Ease
//              while others don't, for example)
//          Tweenf32 for tweening an f32 directly (useful for simply tweening an f32)

use bevy::prelude::*;
// Tween<C, V>

#[derive(Component)]
pub struct Tween<C: Component, V: Ease> {
    // timing fields
    pub paused: bool,
    pub timer: Timer,

    // for knowing how far along the tween is
    pub start: Option<V>,
    pub end: V,

    // the actual field. it needs to be a closure that returns a mutable reference
    // to the field we are tweening
    pub field: fn(&mut C) -> &mut V,
    pub ease_function: EaseFunction,
}

// Send allows for value to be borrowed between threads
// Sync allows for references to be borrowed between threads (basically send for references)
// Ease means the field being accessed can actually use the EaseFunction

// C is the component's struct type, V is the field's struct type
impl<C: Component + Send + Sync, V: Ease + Send + Sync + 'static> Tween<C, V> {
    fn new(
        field: fn(&mut C) -> &mut V, // closure to the field you wanna mutate (|component| {component.field})
        destination: V,              // the value you want the field to tween to
        duration: f32,               // how long the tween lasts 4
        ease_function: EaseFunction, // the easing function you want to use
    ) -> Self {
        Tween {
            paused: false, // start off unpaused but initialise it yourself if you want it paused on start
            timer: Timer::from_seconds(duration, TimerMode::Once),

            start: None, // add Some(field) if you want to define the start directly as another position
            end: destination,

            field,
            ease_function,
        }
    }
}

// Similar tween, but with custom getters and setters for more complex use cases, like Color since it is an enum but
// the colour spaces should implement Ease since they are just comprised of f32s.
// Type must still implement Ease though. implement it yourself if you're about that
// or get claude to if ur a fraud xd
#[derive(Component)]
pub struct SuperTween<C: Component, V: Ease> {
    // timing fields
    pub paused: bool,
    pub timer: Timer,

    // for knowing how far along the tween is
    pub start: Option<V>,
    pub end: V,

    // the getter and setter to the field.
    pub getter: fn(&C) -> V, // closure taken in the component and return the value as is, common sense ig
    pub setter: fn(&mut C, V), // closure that takes in the component and the in-progress tweened field, and then you set the field how you want
    pub ease_function: EaseFunction,
}

impl<C: Component + Send + Sync, V: Ease + Send + Sync + 'static> SuperTween<C, V> {
    fn new(
        getter: fn(&C) -> V, // the getter function example: |component| { component.field }
        setter: fn(&mut C, V), // the setter, >:) |component, tweened_field| { component.field = tweened_field }
        destination: V,        // the end result of the tween, you know the drill for the other ones
        duration: f32,
        ease_function: EaseFunction,
    ) -> Self {
        SuperTween {
            paused: false,
            timer: Timer::from_seconds(duration, TimerMode::Once),

            start: None,
            end: destination,

            getter,
            setter,
            ease_function,
        }
    }
}
