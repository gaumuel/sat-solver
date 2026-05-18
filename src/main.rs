mod cnf;
mod server;
mod solver;
mod sudoku;

use solver::Solver;
use sudoku::SudokuEncoder;
use std::io::{self, Write};

#[allow(dead_code)]
fn verify_solution(grid: &[[u8; 9]; 9]) -> bool {
    find_conflicts(grid).is_empty() && grid.iter().all(|row| row.iter().all(|&v| v != 0))
}

fn find_conflicts(grid: &[[u8; 9]; 9]) -> Vec<(usize, usize, u8)> {
    let mut conflicts = Vec::new();
    for r in 0..9 {
        for c in 0..9 {
            let v = grid[r][c];
            if v == 0 { continue; }
            // Row
            for cc in 0..9 {
                if cc != c && grid[r][cc] == v {
                    conflicts.push((r, c, v));
                    break;
                }
            }
            // Col
            for rr in 0..9 {
                if rr != r && grid[rr][c] == v {
                    if !conflicts.iter().any(|(cr, cc, _)| *cr == r && *cc == c) {
                        conflicts.push((r, c, v));
                    }
                    break;
                }
            }
            // Box
            let br = (r / 3) * 3;
            let bc = (c / 3) * 3;
            for dr in 0..3 {
                for dc in 0..3 {
                    let ri = br + dr;
                    let ci = bc + dc;
                    if (ri != r || ci != c) && grid[ri][ci] == v {
                        if !conflicts.iter().any(|(cr, cc, _)| *cr == r && *cc == c) {
                            conflicts.push((r, c, v));
                        }
                        break;
                    }
                }
            }
        }
    }
    conflicts
}

fn solve_grid(grid: &[[u8; 9]; 9]) -> Option<[[u8; 9]; 9]> {
    let cnf = SudokuEncoder::encode(grid);
    let mut solver = Solver::new(&cnf);
    solver.solve().map(|model| SudokuEncoder::decode(&model))
}

fn print_colored_grid(grid: &[[u8; 9]; 9], given: &[[bool; 9]; 9]) {
    println!("\n    1 2 3   4 5 6   7 8 9");
    println!("  +-------+-------+-------+");
    for r in 0..9 {
        print!(" {} |", r + 1);
        for c in 0..9 {
            if given[r][c] {
                print!("\x1b[32m{}\x1b[0m", grid[r][c]);
            } else if grid[r][c] != 0 {
                print!("\x1b[33m{}\x1b[0m", grid[r][c]);
            } else {
                print!(" ");
            }
            if c == 2 || c == 5 {
                print!(" |");
            } else if c < 8 {
                print!(" ");
            }
        }
        println!(" |");
        if r == 2 || r == 5 {
            println!("  +-------+-------+-------+");
        }
    }
    println!("  +-------+-------+-------+");
    println!("\n  \x1b[32mGreen\x1b[0m = given  \x1b[33mYellow\x1b[0m = your input");
}

fn print_help() {
    println!("\nCommands:");
    println!("  <row> <col> <num>  - Place number (1-9) at row,col");
    println!("  <row> <col> 0      - Clear cell");
    println!("  solve              - Solve and show solution");
    println!("  check              - Check if current board is valid");
    println!("  hint               - Fill one cell with the solution");
    println!("  reset              - Reset to initial puzzle");
    println!("  quit               - Exit");
}

fn run_cli() {
    let initial: [[u8; 9]; 9] = [
        [5, 3, 0, 0, 7, 0, 0, 0, 0],
        [6, 0, 0, 1, 9, 5, 0, 0, 0],
        [0, 9, 8, 0, 0, 0, 0, 6, 0],
        [8, 0, 0, 0, 6, 0, 0, 0, 3],
        [4, 0, 0, 8, 0, 3, 0, 0, 1],
        [7, 0, 0, 0, 2, 0, 0, 0, 6],
        [0, 6, 0, 0, 0, 0, 2, 8, 0],
        [0, 0, 0, 4, 1, 9, 0, 0, 5],
        [0, 0, 0, 0, 8, 0, 0, 7, 9],
    ];

    let mut grid = initial;
    let mut given = [[false; 9]; 9];
    for r in 0..9 {
        for c in 0..9 {
            given[r][c] = initial[r][c] != 0;
        }
    }

    println!("\n\x1b[1m╔══════════════════════════════╗\x1b[0m");
    println!("\x1b[1m║     Welcome to Sudoku CLI!     ║\x1b[0m");
    println!("\x1b[1m╚══════════════════════════════╝\x1b[0m");
    print_help();

    loop {
        print_colored_grid(&grid, &given);
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        let parts: Vec<&str> = input.split_whitespace().collect();

        match input {
            "quit" | "q" | "exit" => break,
            "help" | "h" | "?" => print_help(),
            "solve" => {
                if let Some(solution) = solve_grid(&grid) {
                    println!("\n\x1b[1mSolution:\x1b[0m");
                    print_colored_grid(&solution, &given);
                } else {
                    println!("\n\x1b[31mNo solution exists!\x1b[0m");
                }
            }
            "check" => {
                let conflicts = find_conflicts(&grid);
                if conflicts.is_empty() {
                    let empty = grid.iter().any(|row| row.iter().any(|&v| v == 0));
                    if empty {
                        println!("\n\x1b[32mNo conflicts so far. Keep going!\x1b[0m");
                    } else {
                        println!("\n\x1b[32mCongratulations! The solution is correct!\x1b[0m");
                    }
                } else {
                    println!("\n\x1b[31m{} conflict(s) found:\x1b[0m", conflicts.len());
                    for (r, c, v) in &conflicts {
                        println!("  Cell ({},{}) = {} conflicts with existing values", r + 1, c + 1, v);
                    }
                }
            }
            "hint" => {
                if let Some(solution) = solve_grid(&grid) {
                    let mut found = false;
                    for r in 0..9 {
                        for c in 0..9 {
                            if grid[r][c] == 0 {
                                grid[r][c] = solution[r][c];
                                println!("\nHint: cell ({},{}) = {}", r + 1, c + 1, solution[r][c]);
                                found = true;
                                break;
                            }
                        }
                        if found {
                            break;
                        }
                    }
                    if !found {
                        println!("\nBoard is already full!");
                    }
                } else {
                    println!("\n\x1b[31mNo solution exists from current state!\x1b[0m");
                }
            }
            "reset" => {
                grid = initial;
                println!("\nReset to initial puzzle.");
            }
            _ => {
                if parts.len() == 3 {
                    if let (Ok(row), Ok(col), Ok(num)) =
                        (parts[0].parse::<usize>(), parts[1].parse::<usize>(), parts[2].parse::<u8>())
                    {
                        if row < 1 || row > 9 || col < 1 || col > 9 {
                            println!("\nRow and column must be 1-9.");
                        } else if given[row - 1][col - 1] {
                            println!("\nThat cell is a given, can't change it.");
                        } else if num > 9 {
                            println!("\nNumber must be 0-9 (0 to clear).");
                        } else {
                            grid[row - 1][col - 1] = num;
                        }
                    } else {
                        println!("\nInvalid input. Use: <row> <col> <num>");
                    }
                } else if parts.len() == 2 {
                    if let (Ok(row), Ok(col)) =
                        (parts[0].parse::<usize>(), parts[1].parse::<usize>())
                    {
                        if row < 1 || row > 9 || col < 1 || col > 9 {
                            println!("\nRow and column must be 1-9.");
                        } else if given[row - 1][col - 1] {
                            println!("\nThat cell is a given, can't change it.");
                        } else {
                            grid[row - 1][col - 1] = 0;
                        }
                    } else {
                        println!("\nInvalid input. Use: <row> <col>");
                    }
                } else if !input.is_empty() {
                    println!("\nUnknown command. Type 'help' for commands.");
                }
            }
        }
    }

    println!("\nGoodbye!");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "--server" {
        let port: u16 = if args.len() > 2 {
            args[2].parse().expect("Invalid port number")
        } else {
            8080
        };
        server::run_server(port);
    } else {
        run_cli();
    }
}
