use crate::direction;
use crate::maze::Maze;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct Node {
    position: (usize, usize),
    priority: usize, //priority for the min-heap. Lower is better.
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Algorithm {
    AStar,
    Dijkstra,
    GreedyBestFirst,
}

#[derive(PartialEq)]
pub enum SolverStatus {
    Solving,
    Finished,
    NoPath,
}

pub struct Solver {
    width: usize,
    height: usize,
    walls: Vec<[bool; 4]>,
    algorithm: Algorithm,
    open_set: BinaryHeap<Node>,
    came_from: Vec<Option<(usize, usize)>>,
    pub g_score: Vec<usize>,
    start: (usize, usize),
    end: (usize, usize),
    pub status: SolverStatus,
    pub path: Option<Vec<(usize, usize)>>,
    pub cells_explored: usize,
    pub path_length: Option<usize>,
}

impl Solver {
    pub fn new(
        maze: &Maze,
        start: (usize, usize),
        end: (usize, usize),
        algorithm: Algorithm,
    ) -> Self {
        let mut open_set = BinaryHeap::new();
        let mut g_score = vec![usize::MAX; maze.width * maze.height];

        let start_index = maze.index(start.0, start.1);
        g_score[start_index] = 0;

        let h_cost = Self::heuristic(start, end);
        let priority = match algorithm {
            Algorithm::AStar => h_cost,
            Algorithm::Dijkstra => 0,
            Algorithm::GreedyBestFirst => h_cost,
        };

        open_set.push(Node {
            position: start,
            priority,
        });

        let walls = maze.cells.iter().map(|c| c.walls).collect();

        Self {
            width: maze.width,
            height: maze.height,
            walls,
            algorithm,
            open_set,
            came_from: vec![None; maze.width * maze.height],
            g_score,
            start,
            end,
            status: SolverStatus::Solving,
            path: None,
            cells_explored: 0,
            path_length: None,
        }
    }

    fn index(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    fn heuristic(a: (usize, usize), b: (usize, usize)) -> usize {
        a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
    }

    pub fn step(&mut self) {
        if self.status != SolverStatus::Solving {
            return;
        }

        if let Some(Node { position, .. }) = self.open_set.pop() {
            self.cells_explored += 1;

            if position == self.end {
                let mut path = Vec::new();
                let mut current = self.end;
                while current != self.start {
                    path.push(current);
                    current = self.came_from[self.index(current.0, current.1)].unwrap();
                }
                path.push(self.start);
                path.reverse();

                self.path_length = Some(path.len());
                self.path = Some(path);
                self.status = SolverStatus::Finished;
                return;
            }

            let (row, col) = position;
            let current_index = self.index(row, col);
            let g_cost = self.g_score[current_index];
            let current_walls = self.walls[current_index];

            for dir in 0..4 {
                if !current_walls[dir] {
                    let neighbor_pos = match dir {
                        direction::TOP => (row - 1, col),
                        direction::RIGHT => (row, col + 1),
                        direction::BOTTOM => (row + 1, col),
                        direction::LEFT => (row, col - 1),
                        _ => continue,
                    };

                    let tentative_g_score = g_cost + 1;
                    let neighbor_index = self.index(neighbor_pos.0, neighbor_pos.1);

                    if tentative_g_score < self.g_score[neighbor_index] {
                        self.came_from[neighbor_index] = Some(position);
                        self.g_score[neighbor_index] = tentative_g_score;

                        let h_cost = Self::heuristic(neighbor_pos, self.end);
                        let priority = match self.algorithm {
                            Algorithm::AStar => tentative_g_score + h_cost,
                            Algorithm::Dijkstra => tentative_g_score,
                            Algorithm::GreedyBestFirst => h_cost,
                        };

                        self.open_set.push(Node {
                            position: neighbor_pos,
                            priority,
                        });
                    }
                }
            }
        } else {
            self.status = SolverStatus::NoPath;
        }
    }
}
