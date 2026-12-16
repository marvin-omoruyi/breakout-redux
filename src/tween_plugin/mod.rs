use bevy::{
    curve::{Curve, Ease, EasingCurve},
    ecs::component::Mutable,
    prelude::*,
};

pub struct TweenPlugin;
pub mod tween;
use tween::*;

impl Plugin for TweenPlugin {
    fn build(&self, _: &mut App) {}
}

// drawback is that we must register per component/field duo
// like <Transform, Vec3>
// <yada yada>

// oh my days this is confusing to explain but here i try
// C is a Component, with a marker stating it is mutable (helps bevy engine)
// V is the field type, has the typical Ease so that it can actually be eased, and Send Sync static lifetime allat jazz
// Query get the Entity, Component, and Tween (also a component)
pub fn tween_system<C: Component<Mutability = Mutable>, V: Ease + Send + Sync + Clone + 'static>(
    mut commands: Commands,
    time: Res<Time>,
    tweens_query: Query<(Entity, &mut C, &mut Tween<C, V>)>,
) {
    for (entity, mut component, mut tween) in tweens_query {
        // dont continue the tween while paused
        if tween.paused == true {
            continue;
        }
        // tick the timer
        tween.timer.tick(time.delta());

        // field implements Fn so we must use the bracket syntax to call it, its weird syntax but eh
        let field = (tween.field)(&mut component);

        // the start Option is initialised as None, so if it is None insert the field into the Option
        let start = tween.start.get_or_insert_with(|| field.clone()).clone();

        // just defining the easing curve (start, end, easing_function)
        let easing_curve = EasingCurve::new(start, tween.end.clone(), tween.ease_function);

        // get a sample on where the curve is supposed to be with the tween (0. to 1.)
        // then we just set it to the position
        if let Some(sample) = easing_curve.sample(tween.timer.fraction()) {
            *field = sample;
        }

        // remove the Tween obj when finished :P when finished
        if tween.timer.is_finished() == true {
            commands.entity(entity).remove::<Tween<C, V>>();
        }
    }
}

pub fn supertween_system<
    C: Component<Mutability = Mutable>,
    V: Ease + Send + Sync + Clone + 'static,
>(
    mut commands: Commands,
    time: Res<Time>,
    tweens_query: Query<(Entity, &mut C, &mut SuperTween<C, V>)>,
) {
    for (entity, mut component, mut tween) in tweens_query {
        // dont continue the tween while paused
        if tween.paused == true {
            continue;
        }
        // tick the timer
        tween.timer.tick(time.delta());

        // the start Option is initialised as None, so if it is None insert the field into the Option using the getter

        let field = (tween.getter)(&component);
        let start = tween.start.get_or_insert_with(|| field.clone());

        // just defining the easing curve (start, end, easing_function)
        let easing_curve = EasingCurve::new(start.clone(), tween.end.clone(), tween.ease_function);

        // get a sample on where the curve is supposed to be with the tween (0. to 1.)
        // then we just set it to the position

        if let Some(sample) = easing_curve.sample(tween.timer.fraction()) {
            (tween.setter)(&mut component, sample);
        }

        // remove the Tween obj when finished :P when finished
        if tween.timer.is_finished() == true {
            commands.entity(entity).remove::<SuperTween<C, V>>();
        }
    }
}
