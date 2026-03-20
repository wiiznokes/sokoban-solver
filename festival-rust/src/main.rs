use std::{fs::read_to_string, time::Duration};

use crate::{board::Board, search::SearchEngine};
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
    let board = Board::from_string(&s).unwrap();

    let mut engine = SearchEngine::new();

    let res = engine.solve(board, Duration::from_secs(10).as_millis() as u64, None);

    dbg!(&res);
}
