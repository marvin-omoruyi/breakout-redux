// defines the finite state machine

// trait for any state; must be implemented for each possible state
pub trait State: Copy + Clone {
    fn on_enter(&self);
    fn on_tick(&self);
    fn on_exit(&self);
}

// must make it a resource to work for bevy, and the states it can take must implement state, default, copy and clone
pub struct FiniteStateMachine<S: State + Default + Copy + Clone> {
    current_state: S,
}

// for every finite state machine that takes in S as a type, given S implements State
// couldve used a where statement but im not a good guy
impl<S: State + Default> FiniteStateMachine<S> {
    pub fn new() -> Self {
        let new_fsm = FiniteStateMachine {
            current_state: S::default(),
        };

        new_fsm
    }

    pub fn start(&mut self) {
        self.current_state.on_enter();
    }

    pub fn get_state(&self) -> S {
        self.current_state
    }

    pub fn transition(&mut self, state: S) {
        self.current_state.on_exit();
        self.current_state = state;
        self.current_state.on_enter();
    }

    pub fn tick(&mut self) {
        self.current_state.on_tick();
    }
}

// apparently bevy already has an implementation of a state machine. i guess im too
// used to shitty game engines lol
