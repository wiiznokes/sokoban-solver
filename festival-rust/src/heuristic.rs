// Heuristic functions for A* search

use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashSet},
};

use crate::{
    board::{Board, Position},
    util::DIRECTIONS,
};

// Hungarian algorithm for minimum cost bipartite matching
pub fn hungarian_lower_bound(board: &Board, boxes: &[Position]) -> u32 {
    let n = boxes.len();
    if n == 0 {
        return 0;
    }

    // Simple greedy matching as approximation (true Hungarian is complex)
    // For each box, find closest unmatched goal
    let mut used_goals = vec![false; board.goals.len()];
    let mut total_cost = 0;

    for box_pos in boxes {
        let mut min_dist = u32::MAX;
        let mut best_goal = 0;

        for (i, goal) in board.goals.iter().enumerate() {
            if used_goals[i] {
                continue;
            }
            // let dist = box_pos.manhattan_distance(goal);
            let dist = a_star_distance(board, *box_pos, goal);
            if dist < min_dist {
                min_dist = dist;
                best_goal = i;
            }
        }

        if min_dist < u32::MAX {
            used_goals[best_goal] = true;
            total_cost += min_dist;
        }
    }

    total_cost
}

// Minimum matching heuristic (greedy approximation)
pub fn min_matching_heuristic(board: &Board, boxes: &[Position]) -> u32 {
    hungarian_lower_bound(board, boxes)
}

// Enhanced heuristic considering box mobility
pub fn enhanced_heuristic(board: &Board, boxes: &[Position]) -> u32 {
    let base = min_matching_heuristic(board, boxes);

    // Add penalty for boxes in bad positions
    let mut penalty = 0;
    for box_pos in boxes {
        if board.is_goal(box_pos) {
            continue;
        }

        // Count blocked directions
        let mut blocked = 0;
        for &(dx, dy) in &[(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let next = Position::new(box_pos.x + dx, box_pos.y + dy);
            if board.is_wall(&next) || boxes.iter().any(|b| b == &next) {
                blocked += 1;
            }
        }

        // Boxes with 3+ blocked sides are problematic
        if blocked >= 3 {
            penalty += 10;
        } else if blocked == 2 {
            penalty += 2;
        }
    }

    base + penalty
}

fn a_star_distance(board: &Board, start: Position, goal: &Position) -> u32 {
    let mut open_set = BinaryHeap::new();

    let mut closed_set = HashSet::new();

    struct PositionWrapper {
        position: Position,
        g_cost: u32,
        h_cost: u32,
    }

    impl Eq for PositionWrapper {}
    impl PartialEq for PositionWrapper {
        fn eq(&self, other: &Self) -> bool {
            self.position == other.position
        }
    }

    impl PositionWrapper {
        fn f_cost(&self) -> u32 {
            self.g_cost + self.h_cost
        }
    }

    impl Ord for PositionWrapper {
        fn cmp(&self, other: &Self) -> Ordering {
            other
                .f_cost()
                .cmp(&self.f_cost())
                .then_with(|| other.h_cost.cmp(&self.h_cost))
        }
    }

    impl PartialOrd for PositionWrapper {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.cmp(other))
        }
    }

    let initial = PositionWrapper {
        position: start,
        g_cost: 0,
        h_cost: start.manhattan_distance(goal),
    };

    open_set.push(initial);

    while let Some(current) = open_set.pop() {
        if &current.position == goal {
            return current.g_cost;
        }

        if closed_set.contains(&current.position) {
            continue;
        }

        closed_set.insert(current.position);

        for m in DIRECTIONS {
            let new_pos = Position::new(current.position.x + m.0, current.position.y + m.1);

            let new_state = PositionWrapper {
                position: new_pos,
                g_cost: current.g_cost + 1,
                h_cost: new_pos.manhattan_distance(goal),
            };
            open_set.push(new_state);
        }
    }

    unreachable!()
}
