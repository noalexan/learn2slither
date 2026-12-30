use rand::{Rng, rngs::ThreadRng};
use rust_a_nibbler_wrapper::*;

use crate::action::Action;
use crate::q_table::{GetBest, GetRow, QTable};
use crate::state::{Orientation, State};

const EPSILON_START: f64 = 0.3;
const EPSILON_END: f64 = 0.001;
const EPSILON_DECAY_SHARE: f64 = 0.8;
const MOVES: usize = 128;

pub fn epsilon(generation: usize, generations: usize) -> f64 {
    let progress = generation as f64 / (generations as f64 * EPSILON_DECAY_SHARE);
    (EPSILON_START * (1.0 - progress)).max(EPSILON_END)
}

#[derive(Debug)]
pub struct Environment {
    pub population: usize,
    rng: ThreadRng,
    pub board: Board,
    pub remaining_moves: usize,
}

impl Environment {
    pub fn new(population: usize, width: usize, height: usize) -> Self {
        Self {
            population,
            rng: rand::rng(),
            board: Board::new(width, height),
            remaining_moves: MOVES,
        }
    }

    pub fn get_state(&self) -> (State, Orientation) {
        State::from_board(&self.board)
    }

    pub fn get_action(&mut self, q_table: &mut QTable, state: State, epsilon: f64) -> Action {
        if self.rng.random::<f64>() < epsilon {
            self.rng.random()
        } else {
            q_table.row(state).best()
        }
    }
}
