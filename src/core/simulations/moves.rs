use std::collections::VecDeque;

use super::state::State;

/// Time-ordered snapshots of the intersection occupancy.
#[derive(Clone, Debug)]
pub struct Moves {
    pub states: VecDeque<State>,
}

impl Moves {
    pub fn new() -> Self {
        
        Self { states: VecDeque::new() }
    }
    pub fn add_state(&mut self)  { self.states.push_back(State::new()) }
    pub fn drop_state(&mut self) { self.states.pop_front(); }
}
impl Default for Moves {
    fn default() -> Self {
        Moves::new()
    }
}
