use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use rayon::prelude::*;

use crate::action::Action;
use crate::environment::Environment;
use crate::q_table::{GetBest, GetRow, QTable, q};
use crate::state::State;

const GAMMA: f64 = 0.9;
const ADDED_MOVES_ON_GROW: usize = 128;

const WORKERS: usize = 8;

pub fn step(env: &mut Environment, q_table: &mut QTable, epsilon: f64) {
    let (state, orientation) = env.get_state();
    let action = env.get_action(q_table, state, epsilon);

    let mut snake = env.board.snake_mut();
    let snake_length = snake.length();

    snake.change_direction(orientation.to_board(action).into_direction());
    env.board.update();

    let reward: f64 = if snake_length < env.board.snake().length() {
        env.remaining_moves += ADDED_MOVES_ON_GROW;
        20.0
    } else if snake_length > env.board.snake().length() {
        -5.0
    } else if env.board.snake().is_dead() {
        -10.0
    } else {
        -0.025
    };

    let nq = if env.board.is_stopped() {
        0.0
    } else {
        let (ns, _) = env.get_state();
        let na = q_table.row(ns).best();
        q(q_table, ns, na).value
    };

    q(q_table, state, action).update(reward + GAMMA * nq);

    env.remaining_moves -= 1;
}

#[derive(Default)]
pub struct Games {
    pub scores: Vec<usize>,
    pub lengths: Vec<usize>,
}

pub fn parallel_generation(
    q_table: &mut QTable,
    populations: usize,
    width: usize,
    height: usize,
    epsilon: f64,
    shutdown: &AtomicBool,
) -> (Games, usize) {
    let base = &*q_table;
    let results: Vec<(QTable, Games, usize)> = (0..WORKERS)
        .into_par_iter()
        .map(|worker| {
            let mut environments: Vec<Environment> = (worker..populations)
                .step_by(WORKERS)
                .map(|population| Environment::new(population, width, height))
                .collect();
            let mut local = base.clone();
            let steps = play(&mut environments, &mut local, epsilon, shutdown);

            let games = Games {
                scores: environments.iter().map(|env| env.board.score()).collect(),
                lengths: environments
                    .iter()
                    .map(|env| env.board.snake().length())
                    .collect(),
            };
            (local, games, steps)
        })
        .collect();

    let mut total = Games::default();
    let mut total_steps = 0;
    let mut tables = Vec::with_capacity(results.len());
    for (table, games, steps) in results {
        total_steps += steps;
        total.scores.extend(games.scores);
        total.lengths.extend(games.lengths);
        tables.push(table);
    }

    merge(q_table, &tables);
    (total, total_steps)
}

fn play(
    environments: &mut [Environment],
    q_table: &mut QTable,
    epsilon: f64,
    shutdown: &AtomicBool,
) -> usize {
    let mut steps = 0;

    while !shutdown.load(Ordering::Relaxed) {
        let steps_before = steps;
        for env in environments
            .iter_mut()
            .filter(|env| !env.board.is_stopped() && env.remaining_moves > 0)
        {
            step(env, q_table, epsilon);
            steps += 1;
        }
        if steps == steps_before {
            break;
        }
    }

    steps
}

fn merge(q_table: &mut QTable, copies: &[QTable]) {
    let mut added: HashMap<(State, Action), (f64, u32)> = HashMap::new();

    for (&state, row) in copies.iter().flatten() {
        let base_row = q_table.get(&state);
        for (&action, value) in row {
            let base_visits = base_row
                .and_then(|row| row.get(&action))
                .map_or(0, |value| value.visits);
            let visits = value.visits - base_visits;
            if visits > 0 {
                let (sum, total) = added.entry((state, action)).or_default();
                *sum += value.value * f64::from(visits);
                *total = total.saturating_add(visits);
            }
        }
    }

    for ((state, action), (sum, visits)) in added {
        let value = q(q_table, state, action);
        value.value = sum / f64::from(visits);
        value.visits = value.visits.saturating_add(visits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::q_table::QValue;
    use rust_a_nibbler_wrapper::Board;

    #[test]
    fn merge_weights_values_by_added_visits() {
        let (state, _) = State::from_board(&Board::new(10, 10));
        let table = |value, visits| {
            let mut table = QTable::new();
            *q(&mut table, state, Action::Up) = QValue { value, visits };
            table
        };

        let mut base = table(1.0, 10);
        merge(&mut base, &[table(2.0, 11), table(6.0, 13), table(1.0, 10)]);

        let merged = *q(&mut base, state, Action::Up);
        assert_eq!(merged.value, 5.0);
        assert_eq!(merged.visits, 14);
        assert_eq!(q(&mut base, state, Action::Down).visits, 0);
    }

    #[test]
    fn parallel_generation_plays_every_population() {
        for populations in [0, 3, 20] {
            let mut q_table = QTable::new();
            let (games, steps) = parallel_generation(
                &mut q_table,
                populations,
                10,
                10,
                0.3,
                &AtomicBool::new(false),
            );
            let visits: usize = q_table
                .values()
                .flat_map(|row| row.values())
                .map(|value| value.visits as usize)
                .sum();

            assert_eq!(games.scores.len(), populations);
            assert_eq!(games.lengths.len(), populations);
            assert_eq!(visits, steps);
        }
    }

    #[test]
    fn parallel_generation_stops_on_shutdown() {
        let mut q_table = QTable::new();
        let (_, steps) = parallel_generation(&mut q_table, 20, 10, 10, 0.3, &AtomicBool::new(true));
        assert_eq!(steps, 0);
    }
}
