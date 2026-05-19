mod server;

use sat_solver::{solve_native, hint_native, check_native};
use std::io::{self, Write};

const INITIAL: [u8; 81] = [
    5,3,0,0,7,0,0,0,0,
    6,0,0,1,9,5,0,0,0,
    0,9,8,0,0,0,0,6,0,
    8,0,0,0,6,0,0,0,3,
    4,0,0,8,0,3,0,0,1,
    7,0,0,0,2,0,0,0,6,
    0,6,0,0,0,0,2,8,0,
    0,0,0,4,1,9,0,0,5,
    0,0,0,0,8,0,0,7,9,
];

fn print_colored_grid(grid: &[u8; 81], given: &[bool; 81]) {
    println!("\n    1 2 3   4 5 6   7 8 9");
    println!("  +-------+-------+-------+");
    for r in 0..9 {
        print!(" {} |", r + 1);
        for c in 0..9 {
            let idx = r * 9 + c;
            if given[idx] {
                print!("\x1b[32m{}\x1b[0m", grid[idx]);
            } else if grid[idx] != 0 {
                print!("\x1b[33m{}\x1b[0m", grid[idx]);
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
    let mut grid = INITIAL;
    let mut given = [false; 81];
    for i in 0..81 {
        given[i] = INITIAL[i] != 0;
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
                if let Some(solution) = solve_native(&grid) {
                    println!("\n\x1b[1mSolution:\x1b[0m");
                    print_colored_grid(&solution, &given);
                } else {
                    println!("\n\x1b[31mNo solution exists!\x1b[0m");
                }
            }
            "check" => {
                let (valid, conflicts) = check_native(&grid);
                if valid {
                    let empty = grid.iter().any(|&v| v == 0);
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
                if let Some((row, col, value)) = hint_native(&grid) {
                    grid[(row - 1) * 9 + (col - 1)] = value;
                    println!("\nHint: cell ({},{}) = {}", row, col, value);
                } else {
                    println!("\n\x1b[31mNo solution exists from current state!\x1b[0m");
                }
            }
            "reset" => {
                grid = INITIAL;
                println!("\nReset to initial puzzle.");
            }
            _ => {
                if parts.len() == 3 {
                    if let (Ok(row), Ok(col), Ok(num)) =
                        (parts[0].parse::<usize>(), parts[1].parse::<usize>(), parts[2].parse::<u8>())
                    {
                        if row < 1 || row > 9 || col < 1 || col > 9 {
                            println!("\nRow and column must be 1-9.");
                        } else {
                            let idx = (row - 1) * 9 + (col - 1);
                            if given[idx] {
                                println!("\nThat cell is a given, can't change it.");
                            } else if num > 9 {
                                println!("\nNumber must be 0-9 (0 to clear).");
                            } else {
                                grid[idx] = num;
                            }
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
                        } else {
                            let idx = (row - 1) * 9 + (col - 1);
                            if given[idx] {
                                println!("\nThat cell is a given, can't change it.");
                            } else {
                                grid[idx] = 0;
                            }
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
