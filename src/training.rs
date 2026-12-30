use crate::environment::Environment;
use crate::q_table::{GetBest, GetRow, QTable, q};

const GAMMA: f64 = 0.9;
const ADDED_MOVES_ON_GROW: usize = 128;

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
