use std::fs;
use std::io::{self, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::environment::{Environment, epsilon};
use crate::q_table::{GetBest, GetRow, Loadable, QTable, Savable};
use crate::training::{Games, parallel_generation, step};
use clap::Parser;
use minifb::{Window, WindowOptions};
use rust_a_nibbler_wrapper::*;
use state::State;
use std::collections::HashMap;

pub mod action;
pub mod environment;
pub mod q_table;
pub mod state;
pub mod training;

const WIDTH: usize = 500;
const HEIGHT: usize = 500;

const SIMULTANEOUS: usize = 1024;
const GENERATIONS: usize = 10;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short, long, conflicts_with = "demo", default_value_t = GENERATIONS)]
    generations: usize,

    #[arg(short, long, conflicts_with = "demo", default_value_t = SIMULTANEOUS)]
    populations: usize,

    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    #[arg(long)]
    load: Option<String>,

    #[arg(long, num_args=0..=1, default_missing_value = "", conflicts_with = "demo")]
    save: Option<String>,

    #[arg(long, requires = "load", default_value_t = false)]
    demo: bool,

    #[arg(long, default_value_t = false)]
    profile: bool,

    #[arg(long, conflicts_with = "demo", default_value_t = false)]
    headless: bool,

    #[arg(long, default_value_t = 10)]
    width: usize,

    #[arg(long, default_value_t = 10)]
    height: usize,
}

fn main() {
    let args = Args::parse();

    let mut q_table: QTable = match &args.load {
        Some(path) => QTable::load(path).unwrap(),
        _ => HashMap::new(),
    };

    let shutdown_flag = Arc::new(AtomicBool::new(false));
    let shutdown_flag_clone = shutdown_flag.clone();

    ctrlc::set_handler(move || {
        if shutdown_flag_clone.swap(true, Ordering::Relaxed) {
            std::process::exit(130);
        }
        println!("\n\n\x1b[33m✨ SIGINT received — stopping simulation...\x1b[0m");
    })
    .expect("Failed to set SIGINT handler");

    let mut total_steps: usize = 0;
    let training_start = Instant::now();
    let (mut window, mut framebuffer) = if args.headless {
        (None, None)
    } else {
        (
            Window::new(
                "qLearning - learn2slither",
                WIDTH,
                HEIGHT,
                WindowOptions::default(),
            )
            .ok(),
            Some(Box::new([0xff0000; WIDTH * HEIGHT])),
        )
    };

    if args.demo {
        loop {
            let mut board = Board::new(args.width, args.height);
            let mut remaining_moves = 64;

            if !window.as_ref().unwrap().is_open() || shutdown_flag.load(Ordering::Relaxed) {
                break;
            }

            loop {
                if !window.as_ref().unwrap().is_open()
                    || shutdown_flag.load(Ordering::Relaxed)
                    || board.is_stopped()
                    || remaining_moves <= 0
                {
                    break;
                }

                let (state, orientation) = State::from_board(&board);
                let action = q_table.row(state).best();

                let mut snake = board.snake_mut();
                let length = snake.length();

                snake.change_direction(orientation.to_board(action).into_direction());
                board.update();

                if length < board.snake().length() {
                    remaining_moves += 32;
                }

                remaining_moves -= 1;

                if let Some(fb) = framebuffer.as_mut() {
                    for y in 0..HEIGHT {
                        for x in 0..WIDTH {
                            let tile_x =
                                (x as f64 / WIDTH as f64 * board.width() as f64).floor() as usize;
                            let tile_y =
                                (y as f64 / HEIGHT as f64 * board.height() as f64).floor() as usize;

                            fb[(y) * WIDTH + (x)] = match board.at(tile_x, tile_y) {
                                TileType::Wall => 0xe6e6e6,
                                TileType::Empty => 0x1a1a1a,
                                TileType::GreenApple => 0x33cc33,
                                TileType::RedApple => 0xcc3333,
                                TileType::SnakeBody => 0xcc804d,
                                TileType::Way => 0x1a2633,
                            }
                        }
                    }

                    if let Some(w) = window.as_mut() {
                        w.update_with_buffer(fb.as_ref(), WIDTH, HEIGHT).unwrap();
                    }
                }
            }

            if args.verbose {
                let score = board.score();
                let length = board.snake().length();

                println!(
                    "\x1b[32;1mscore: {:5}\x1b[0m, \x1b[33;1mlength: {:3}\x1b[0m",
                    score, length
                );
            }
        }
    } else {
        'training: for generation in 0..args.generations {
            let epsilon = epsilon(generation, args.generations);
            let step_start = Instant::now();
            let games = if args.headless {
                let (games, steps) = parallel_generation(
                    &mut q_table,
                    args.populations,
                    args.width,
                    args.height,
                    epsilon,
                    &shutdown_flag,
                );
                total_steps += steps;
                if shutdown_flag.load(Ordering::Relaxed) {
                    break 'training;
                }
                games
            } else {
                let mut environments: Vec<Environment> = (0..args.populations)
                    .map(|population| Environment::new(population, args.width, args.height))
                    .collect();

                loop {
                    if shutdown_flag.load(Ordering::Relaxed) {
                        break 'training;
                    }

                    let active_environments: Vec<_> = environments
                        .iter_mut()
                        .filter(|env| !env.board.is_stopped() && env.remaining_moves > 0)
                        .collect();

                    if window.as_ref().is_some_and(|window| !window.is_open())
                        || active_environments.is_empty()
                    {
                        break;
                    }

                    for env in active_environments {
                        step(env, &mut q_table, epsilon);
                        total_steps += 1;

                        let boards_on_row = args.populations.isqrt();

                        let board_width = WIDTH as f64 / boards_on_row as f64;
                        let board_height = HEIGHT as f64 / boards_on_row as f64;

                        let board_x =
                            ((env.population % boards_on_row) as f64 * board_width) as usize;
                        let board_y =
                            ((env.population / boards_on_row) as f64 * board_height) as usize;

                        let cell_width = board_width / env.board.width() as f64;
                        let cell_height = board_height / env.board.height() as f64;

                        for y in 0..(board_height.floor() as usize) {
                            for x in 0..(board_width.floor() as usize) {
                                let tile_x = (x as f64 / cell_width).floor() as usize;
                                let tile_y = (y as f64 / cell_height).floor() as usize;

                                if let Some(fb) = framebuffer.as_mut() {
                                    fb[(y + board_y) * WIDTH + (x + board_x)] =
                                        match env.board.at(tile_x, tile_y) {
                                            TileType::Wall => 0xe6e6e6,
                                            TileType::Empty => 0x1a1a1a,
                                            TileType::GreenApple => 0x33cc33,
                                            TileType::RedApple => 0xcc3333,
                                            TileType::SnakeBody => 0xcc804d,
                                            TileType::Way => 0x1a2633,
                                        }
                                }
                            }
                        }
                    }

                    if let Some(w) = window.as_mut()
                        && let Some(fb) = framebuffer.as_ref()
                    {
                        w.update_with_buffer(fb.as_ref(), WIDTH, HEIGHT).unwrap();
                    }
                }

                Games {
                    scores: environments.iter().map(|env| env.board.score()).collect(),
                    lengths: environments
                        .iter()
                        .map(|env| env.board.snake().length())
                        .collect(),
                }
            };

            if args.profile {
                let step_ms = step_start.elapsed().as_secs_f64() * 1000.0;
                eprintln!("PROFILE: step_ms={:.3}", step_ms);
            }

            if args.verbose {
                let scores = games.scores;
                let len = scores.len();
                let score_min = scores.iter().copied().min().unwrap_or(0);
                let score_max = scores.iter().copied().max().unwrap_or(0);
                let score_mean: f64 = if len > 0 {
                    scores.iter().sum::<usize>() as f64 / len as f64
                } else {
                    0.0
                };

                let lengths = games.lengths;
                let len_min = lengths.iter().min().copied().unwrap_or(0);
                let len_max = lengths.iter().max().copied().unwrap_or(0);
                let len_mean: f64 = if !lengths.is_empty() {
                    lengths.iter().sum::<usize>() as f64 / lengths.len() as f64
                } else {
                    0.0
                };

                println!(
                    "\x1b[31;1mGeneration {:5}/{}\x1b[0m\t=>\t\x1b[32;1mscore(min): {:5}\x1b[0m\t\x1b[33;1mscore(max): {:5}\x1b[0m\t\x1b[34;1mscore(mean): {:.2}\x1b[0m\t\x1b[35;1mlen(min): {:4}\x1b[0m\t\x1b[36;1mlen(max): {:4}\x1b[0m\t\x1b[33;1mlen(mean): {:.2}\x1b[0m",
                    generation + 1,
                    args.generations,
                    score_min,
                    score_max,
                    score_mean,
                    len_min,
                    len_max,
                    len_mean
                );
            }
        }

        if args.profile {
            let seconds = training_start.elapsed().as_secs_f64();
            eprintln!(
                "PROFILE: total_steps={} total_s={:.3} steps_per_s={:.0}",
                total_steps,
                seconds,
                total_steps as f64 / seconds
            );
        }

        let save_requested = if shutdown_flag.load(Ordering::Relaxed) {
            println!(
                "\n\x1b[33m✨ Training interrupted — save Q-table before exiting? [y/N]: \x1b[0m"
            );
            io::stdout().flush().unwrap();
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
            let confirmed = input.trim().eq_ignore_ascii_case("y");
            if !confirmed {
                println!("\x1b[33m✗ Save skipped.\x1b[0m");
            }
            confirmed
        } else {
            println!("\x1b[32m✓ Training complete.\x1b[0m");
            args.save.is_some()
        };

        if save_requested {
            let path = args.save.filter(|p| !p.is_empty()).unwrap_or_else(|| {
                format!(
                    "models/learn2slither_{}p{}g.qTable",
                    args.populations, args.generations
                )
            });

            if let Some(parent) = std::path::Path::new(&path).parent() {
                let _ = fs::create_dir_all(parent);
            }

            q_table.save(&path).unwrap();
            println!("\x1b[32m✓ Q-table saved to '{}'\x1b[0m", path);
        }
    }
}
