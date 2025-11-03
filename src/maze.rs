use crate::direction;
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    pub walls: [bool; 4],
    pub visited: bool, //generation
}

impl Cell {
    pub fn new(row: usize, col: usize) -> Self {
        Self {
            row,
            col,
            walls: [true, true, true, true],
            visited: false,
        }
    }
}

pub struct Maze {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl Maze {
    pub fn new(width: usize, height: usize) -> Self {
        let mut cells = Vec::with_capacity(width * height);
        for row in 0..height {
            for col in 0..width {
                cells.push(Cell::new(row, col));
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    pub fn index(&self, row: usize, col: usize) -> usize {
        row * self.width + col
    }

    pub fn generate(&mut self) {
        let mut rng = ::rand::thread_rng();
        let mut stack = Vec::new();
        let start_index = rng.gen_range(0..self.cells.len());
        self.cells[start_index].visited = true;
        stack.push(start_index);

        while let Some(current_index) = stack.pop() {
            let current_cell = self.cells[current_index];
            let (row, col) = (current_cell.row, current_cell.col);

            let mut neighbors = Vec::new();
            if row > 0 && !self.cells[self.index(row - 1, col)].visited {
                neighbors.push(direction::TOP);
            }
            if col < self.width - 1 && !self.cells[self.index(row, col + 1)].visited {
                neighbors.push(direction::RIGHT);
            }
            if row < self.height - 1 && !self.cells[self.index(row + 1, col)].visited {
                neighbors.push(direction::BOTTOM);
            }
            if col > 0 && !self.cells[self.index(row, col - 1)].visited {
                neighbors.push(direction::LEFT);
            }

            if !neighbors.is_empty() {
                stack.push(current_index);
                let dir = neighbors[rng.gen_range(0..neighbors.len())];
                let (nr, nc) = match dir {
                    direction::TOP => (row - 1, col),
                    direction::RIGHT => (row, col + 1),
                    direction::BOTTOM => (row + 1, col),
                    direction::LEFT => (row, col - 1),
                    _ => unreachable!(),
                };
                let neighbor_index = self.index(nr, nc);
                match dir {
                    direction::TOP => {
                        self.cells[current_index].walls[direction::TOP] = false;
                        self.cells[neighbor_index].walls[direction::BOTTOM] = false;
                    }
                    direction::RIGHT => {
                        self.cells[current_index].walls[direction::RIGHT] = false;
                        self.cells[neighbor_index].walls[direction::LEFT] = false;
                    }
                    direction::BOTTOM => {
                        self.cells[current_index].walls[direction::BOTTOM] = false;
                        self.cells[neighbor_index].walls[direction::TOP] = false;
                    }
                    direction::LEFT => {
                        self.cells[current_index].walls[direction::LEFT] = false;
                        self.cells[neighbor_index].walls[direction::RIGHT] = false;
                    }
                    _ => unreachable!(),
                }
                self.cells[neighbor_index].visited = true;
                stack.push(neighbor_index);
            }
        }
        for cell in &mut self.cells {
            cell.visited = false;
        }
    }
}
