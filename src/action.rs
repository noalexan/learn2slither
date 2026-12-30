use rust_a_nibbler_wrapper::*;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

use rand::{
    Rng,
    distr::{Distribution, StandardUniform},
};

#[repr(usize)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, EnumIter, Serialize, Deserialize)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
}

impl Action {
    pub fn into_direction(self) -> Direction {
        match self {
            Action::Up => Direction::Up,
            Action::Down => Direction::Down,
            Action::Left => Direction::Left,
            Action::Right => Direction::Right,
        }
    }
}

impl Distribution<Action> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Action {
        use rand::seq::IteratorRandom;
        Action::iter().choose(rng).unwrap()
    }
}
