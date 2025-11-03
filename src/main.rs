mod direction;
mod maze;
mod solver;

use macroquad::prelude::*;
use maze::Maze;
use solver::{Algorithm, Solver, SolverStatus};

fn window_conf() -> Conf {
    Conf {
        window_title: "Pathfinding Algorithm Comparison".to_owned(),
        window_width: 1200,
        window_height: 800,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let (maze_width, maze_height) = (60, 40);
    let mut maze = Maze::new(maze_width, maze_height);
    maze.generate();

    let start = (0, 0);
    let end = (maze_height - 1, maze_width - 1);
    let mut current_algorithm = Algorithm::AStar;
    let mut solver = Solver::new(&maze, start, end, current_algorithm);

    let cell_width = screen_width() / maze.width as f32;
    let cell_height = screen_height() / maze.height as f32;

    loop {
        let mut reset_solver = false;
        if is_key_pressed(KeyCode::R) {
            maze = Maze::new(maze_width, maze_height);
            maze.generate();
            reset_solver = true;
        }
        if is_key_pressed(KeyCode::Key1) {
            current_algorithm = Algorithm::AStar;
            reset_solver = true;
        }
        if is_key_pressed(KeyCode::Key2) {
            current_algorithm = Algorithm::Dijkstra;
            reset_solver = true;
        }
        if is_key_pressed(KeyCode::Key3) {
            current_algorithm = Algorithm::GreedyBestFirst;
            reset_solver = true;
        }

        if reset_solver {
            solver = Solver::new(&maze, start, end, current_algorithm);
        }

        if solver.status == SolverStatus::Solving {
            solver.step();
        }

        clear_background(BLACK);

        //  visited cells (heat map)
        let max_g = *solver
            .g_score
            .iter()
            .filter(|&&g| g != usize::MAX)
            .max()
            .unwrap_or(&1) as f32;
        for r in 0..maze.height {
            for c in 0..maze.width {
                let g = solver.g_score[maze.index(r, c)];
                if g != usize::MAX {
                    let heat = g as f32 / max_g;
                    let color = Color::new(0.6 * heat, 0.1, 1.0 - heat, 0.9);
                    draw_rectangle(
                        c as f32 * cell_width,
                        r as f32 * cell_height,
                        cell_width,
                        cell_height,
                        color,
                    );
                }
            }
        }

        // final path
        if let Some(ref p) = solver.path {
            for (r, c) in p {
                draw_rectangle(
                    *c as f32 * cell_width,
                    *r as f32 * cell_height,
                    cell_width,
                    cell_height,
                    YELLOW,
                );
            }
        }

        //maze walls
        for r in 0..maze.height {
            for c in 0..maze.width {
                let cell = maze.cells[maze.index(r, c)];
                let x = c as f32 * cell_width;
                let y = r as f32 * cell_height;
                if cell.walls[direction::TOP] {
                    draw_line(x, y, x + cell_width, y, 2.0, WHITE);
                }
                if cell.walls[direction::RIGHT] {
                    draw_line(
                        x + cell_width,
                        y,
                        x + cell_width,
                        y + cell_height,
                        2.0,
                        WHITE,
                    );
                }
                if cell.walls[direction::BOTTOM] {
                    draw_line(
                        x,
                        y + cell_height,
                        x + cell_width,
                        y + cell_height,
                        2.0,
                        WHITE,
                    );
                }
                if cell.walls[direction::LEFT] {
                    draw_line(x, y, x, y + cell_height, 2.0, WHITE);
                }
            }
        }

        //space for text ui
        draw_rectangle(10.0, 10.0, 480.0, 135.0, Color::new(0.0, 0.0, 0.0, 0.7));

        let algorithm_name = match current_algorithm {
            Algorithm::AStar => "A* Search",
            Algorithm::Dijkstra => "Dijkstra's Algorithm",
            Algorithm::GreedyBestFirst => "Greedy Best-First Search",
        };
        draw_text(
            &format!("Algorithm: {}", algorithm_name),
            20.0,
            30.0,
            30.0,
            WHITE,
        );

        let status_text = match solver.status {
            SolverStatus::Solving => "Status: Solving...",
            SolverStatus::Finished => "Status: Finished!",
            SolverStatus::NoPath => "Status: No Path Found!",
        };
        draw_text(status_text, 20.0, 65.0, 30.0, WHITE);

        draw_text(
            "Controls: [1] A* | [2] Dijkstra | [3] Greedy | [R] New Maze",
            20.0,
            95.0,
            20.0,
            WHITE,
        );

        if solver.status != SolverStatus::Solving {
            if let (Some(length), explored) = (solver.path_length, solver.cells_explored) {
                let stats_text = format!(
                    "Stats: Path Length: {} | Cells Explored: {}",
                    length, explored
                );
                draw_text(&stats_text, 20.0, 125.0, 20.0, WHITE);
            }
        }

        next_frame().await
    }
}
