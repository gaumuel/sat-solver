use crate::cnf::Cnf;

/// Encode a Sudoku puzzle as a CNF formula.
///
/// Variables: x(r, c, n) = cell at row r, column c contains number n
/// Indexing: 1-based, so x(r,c,n) maps to variable (r-1)*81 + (c-1)*9 + n
pub struct SudokuEncoder;

impl SudokuEncoder {
    #[allow(dead_code)]
    pub const SIZE: usize = 9;

    /// Convert (row, col, num) to variable index (1-based)
    fn var(r: usize, c: usize, n: usize) -> i32 {
        ((r - 1) * 81 + (c - 1) * 9 + n) as i32
    }

    /// Encode a Sudoku puzzle to CNF.
    /// `grid` is a 9x9 array where 0 means empty.
    pub fn encode(grid: &[[u8; 9]; 9]) -> Cnf {
        let mut cnf = Cnf::new(729); // 9*9*9 variables

        // 1. Each cell has at least one value
        for r in 1..=9 {
            for c in 1..=9 {
                let clause: Vec<i32> = (1..=9).map(|n| Self::var(r, c, n)).collect();
                cnf.add_clause(clause);
            }
        }

        // 2. Each cell has at most one value
        for r in 1..=9 {
            for c in 1..=9 {
                for n1 in 1..=9 {
                    for n2 in (n1 + 1)..=9 {
                        cnf.add_clause(vec![
                            -Self::var(r, c, n1),
                            -Self::var(r, c, n2),
                        ]);
                    }
                }
            }
        }

        // 3. Each row has each number exactly once (at most once)
        for r in 1..=9 {
            for n in 1..=9 {
                for c1 in 1..=9 {
                    for c2 in (c1 + 1)..=9 {
                        cnf.add_clause(vec![
                            -Self::var(r, c1, n),
                            -Self::var(r, c2, n),
                        ]);
                    }
                }
            }
        }

        // 4. Each column has each number exactly once (at most once)
        for c in 1..=9 {
            for n in 1..=9 {
                for r1 in 1..=9 {
                    for r2 in (r1 + 1)..=9 {
                        cnf.add_clause(vec![
                            -Self::var(r1, c, n),
                            -Self::var(r2, c, n),
                        ]);
                    }
                }
            }
        }

        // 5. Each 3x3 box has each number exactly once (at most once)
        for br in 0..3 {
            for bc in 0..3 {
                for n in 1..=9 {
                    let cells: Vec<(usize, usize)> = (0..3)
                        .flat_map(|dr| (0..3).map(move |dc| (br * 3 + dr + 1, bc * 3 + dc + 1)))
                        .collect();
                    for i in 0..cells.len() {
                        for j in (i + 1)..cells.len() {
                            let (r1, c1) = cells[i];
                            let (r2, c2) = cells[j];
                            cnf.add_clause(vec![
                                -Self::var(r1, c1, n),
                                -Self::var(r2, c2, n),
                            ]);
                        }
                    }
                }
            }
        }

        // 6. Add givens as unit clauses
        for r in 0..9 {
            for c in 0..9 {
                if grid[r][c] != 0 {
                    cnf.add_clause(vec![Self::var(r + 1, c + 1, grid[r][c] as usize)]);
                }
            }
        }

        cnf
    }

    /// Decode a solution model back to a 9x9 grid.
    pub fn decode(model: &[bool]) -> [[u8; 9]; 9] {
        let mut grid = [[0u8; 9]; 9];
        for r in 0..9 {
            for c in 0..9 {
                for n in 1..=9 {
                    let var_idx = Self::var(r + 1, c + 1, n) as usize;
                    if model[var_idx] {
                        grid[r][c] = n as u8;
                    }
                }
            }
        }
        grid
    }
}

#[allow(dead_code)]
pub fn print_grid(grid: &[[u8; 9]; 9]) {
    println!("+-------+-------+-------+");
    for r in 0..9 {
        print!("| ");
        for c in 0..9 {
            if grid[r][c] == 0 {
                print!(". ");
            } else {
                print!("{} ", grid[r][c]);
            }
            if c == 2 || c == 5 {
                print!("| ");
            }
        }
        println!("|");
        if r == 2 || r == 5 {
            println!("+-------+-------+-------+");
        }
    }
    println!("+-------+-------+-------+");
}
