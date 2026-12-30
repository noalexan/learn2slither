use rust_a_nibbler_wrapper::*;
use serde::{Deserialize, Serialize};

use crate::action::Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Obstacle {
    Wall,
    Body,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Distance {
    Adjacent,
    Near,
    Medium,
    Far,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Apple {
    None,
    GreenAdjacent,
    GreenFar,
    RedAdjacent,
    RedFar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Ray {
    obstacle: Obstacle,
    distance: Distance,
    apple: Apple,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct State {
    up: Ray,
    down: Ray,
    left: Ray,
    right: Ray,
}

#[derive(Clone, Copy, Debug)]
pub struct Orientation {
    up: Action,
    down: Action,
    left: Action,
    right: Action,
}

impl Orientation {
    pub fn to_board(self, action: Action) -> Action {
        match action {
            Action::Up => self.up,
            Action::Down => self.down,
            Action::Left => self.left,
            Action::Right => self.right,
        }
    }
}

impl Ray {
    fn cast(board: &Board, dx: isize, dy: isize) -> Self {
        let head = board.snake().head();
        let (mut x, mut y) = (head.x, head.y);
        let mut distance = 0;
        let mut apple = Apple::None;

        let obstacle = loop {
            distance += 1;
            let tile = match (x.checked_add_signed(dx), y.checked_add_signed(dy)) {
                (Some(nx), Some(ny)) if nx < board.width() && ny < board.height() => {
                    (x, y) = (nx, ny);
                    board.at(x, y)
                }
                _ => TileType::Wall,
            };

            match tile {
                TileType::Wall => break Obstacle::Wall,
                TileType::SnakeBody => break Obstacle::Body,
                TileType::GreenApple if apple == Apple::None => {
                    apple = if distance == 1 {
                        Apple::GreenAdjacent
                    } else {
                        Apple::GreenFar
                    };
                }
                TileType::RedApple if apple == Apple::None => {
                    apple = if distance == 1 {
                        Apple::RedAdjacent
                    } else {
                        Apple::RedFar
                    };
                }
                _ => {}
            }
        };

        let distance = match distance {
            1 => Distance::Adjacent,
            2 => Distance::Near,
            3..=4 => Distance::Medium,
            _ => Distance::Far,
        };

        Ray {
            obstacle,
            distance,
            apple,
        }
    }
}

impl State {
    pub fn from_board(board: &Board) -> (Self, Orientation) {
        Self::canonical(
            Ray::cast(board, 0, -1),
            Ray::cast(board, 0, 1),
            Ray::cast(board, -1, 0),
            Ray::cast(board, 1, 0),
        )
    }

    fn canonical(up: Ray, down: Ray, left: Ray, right: Ray) -> (Self, Orientation) {
        let mut axes = [
            [(up, Action::Up), (down, Action::Down)],
            [(left, Action::Left), (right, Action::Right)],
        ];
        for axis in &mut axes {
            axis.sort_by_key(|&(ray, _)| ray);
        }
        axes.sort_by_key(|axis| axis.map(|(ray, _)| ray));

        let [[up, down], [left, right]] = axes;
        (
            State {
                up: up.0,
                down: down.0,
                left: left.0,
                right: right.0,
            },
            Orientation {
                up: up.1,
                down: down.1,
                left: left.1,
                right: right.1,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ray(obstacle: Obstacle, distance: Distance, apple: Apple) -> Ray {
        Ray {
            obstacle,
            distance,
            apple,
        }
    }

    const A: Ray = ray(Obstacle::Wall, Distance::Far, Apple::GreenFar);
    const B: Ray = ray(Obstacle::Body, Distance::Adjacent, Apple::None);
    const C: Ray = ray(Obstacle::Wall, Distance::Adjacent, Apple::None);
    const D: Ray = ray(Obstacle::Wall, Distance::Medium, Apple::RedAdjacent);

    #[test]
    fn equivalent_views_share_a_state() {
        let views = [
            [A, B, C, D],
            [B, A, C, D],
            [A, B, D, C],
            [B, A, D, C],
            [C, D, A, B],
            [D, C, A, B],
            [C, D, B, A],
            [D, C, B, A],
        ];
        let (expected, _) = State::canonical(A, B, C, D);

        for [up, down, left, right] in views {
            let (state, orientation) = State::canonical(up, down, left, right);
            assert_eq!(state, expected);

            for (action, seen) in [
                (Action::Up, state.up),
                (Action::Down, state.down),
                (Action::Left, state.left),
                (Action::Right, state.right),
            ] {
                let actual = match orientation.to_board(action) {
                    Action::Up => up,
                    Action::Down => down,
                    Action::Left => left,
                    Action::Right => right,
                };
                assert_eq!(actual, seen);
            }
        }
    }

    #[test]
    fn different_views_stay_different() {
        assert_ne!(
            State::canonical(A, B, C, D).0,
            State::canonical(A, C, B, D).0
        );
    }

    #[test]
    fn walls_and_bodies_are_told_apart() {
        assert_ne!(
            State::canonical(A, B, D, D).0,
            State::canonical(A, C, D, D).0
        );
    }
}
