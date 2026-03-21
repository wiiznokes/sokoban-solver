use std::{fs::read_to_string, ops::AddAssign, time::Duration};

use crate::{
    board::{Board, Position},
    search::SearchEngine,
};
use festival_rust::SolveResult;

mod board;
mod deadlock;
mod distance;
mod heuristic;
mod pattern_db;
mod search;
mod util;

fn main() {
    let s = read_to_string("niveau.txt").unwrap();
    let mut board = Board::from_string(&s).unwrap();
;
    println!("{board}");
    let mut engine = SearchEngine::new();

    let res = engine.solve(
        board.clone(),
        Duration::from_secs(10).as_millis() as u64,
        None,
    );

    if let Some(solution) = &res.solution {
        for c in solution.chars() {
            match c {
                'u' => {
                    board.player += Position::up();
                }
                'U' => {
                    board.player += Position::up();
                    let boxe = board
                        .boxes
                        .iter_mut()
                        .find(|p| *p == &board.player)
                        .unwrap();
                    boxe.add_assign(Position::up());
                }

                'r' => {
                    board.player += Position::right();
                }
                'R' => {
                    board.player += Position::right();
                    let boxe = board
                        .boxes
                        .iter_mut()
                        .find(|p| *p == &board.player)
                        .unwrap();
                    boxe.add_assign(Position::right());
                }

                'd' => {
                    board.player += Position::down();
                }
                'D' => {
                    board.player += Position::down();
                    let boxe = board
                        .boxes
                        .iter_mut()
                        .find(|p| *p == &board.player)
                        .unwrap();
                    boxe.add_assign(Position::down());
                }

                'l' => {
                    board.player += Position::left();
                }
                'L' => {
                    board.player += Position::left();
                    let boxe = board
                        .boxes
                        .iter_mut()
                        .find(|p| *p == &board.player)
                        .unwrap();
                    boxe.add_assign(Position::left());
                }

                _ => unreachable!(),
            }
        }
    }
    println!();
    println!("-----------------");
    println!("solved: {}", res.solved);
    println!("moves: {}", res.moves);
    println!("pushes: {}", res.pushes);
    println!("node searched: {}", res.nodes_searched);
    println!("time (ms): {}", res.time_ms);
    println!();
    println!("{board}");
}
