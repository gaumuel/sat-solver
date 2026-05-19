pub mod cnf;
pub mod solver;
pub mod sudoku;

use wasm_bindgen::prelude::*;

// Native API for CLI/server
pub fn solve_native(grid: &[u8; 81]) -> Option<[u8; 81]> {
    let mut g = [[0u8; 9]; 9];
    for i in 0..81 {
        g[i / 9][i % 9] = grid[i];
    }
    let cnf = sudoku::SudokuEncoder::encode(&g);
    let mut s = solver::Solver::new(&cnf);
    s.solve().map(|model| {
        let solution = sudoku::SudokuEncoder::decode(&model);
        let mut out = [0u8; 81];
        for i in 0..81 {
            out[i] = solution[i / 9][i % 9];
        }
        out
    })
}

pub fn hint_native(grid: &[u8; 81]) -> Option<(usize, usize, u8)> {
    let mut g = [[0u8; 9]; 9];
    for i in 0..81 {
        g[i / 9][i % 9] = grid[i];
    }
    let cnf = sudoku::SudokuEncoder::encode(&g);
    let mut s = solver::Solver::new(&cnf);
    s.solve().map(|model| {
        let solution = sudoku::SudokuEncoder::decode(&model);
        for r in 0..9 {
            for c in 0..9 {
                if g[r][c] == 0 {
                    return (r + 1, c + 1, solution[r][c]);
                }
            }
        }
        unreachable!()
    })
}

pub fn check_native(grid: &[u8; 81]) -> (bool, Vec<(usize, usize, u8)>) {
    let mut g = [[0u8; 9]; 9];
    for i in 0..81 {
        g[i / 9][i % 9] = grid[i];
    }
    let conflicts = find_conflicts(&g);
    (conflicts.is_empty(), conflicts)
}

fn find_conflicts(grid: &[[u8; 9]; 9]) -> Vec<(usize, usize, u8)> {
    let mut conflicts = Vec::new();
    for r in 0..9 {
        for c in 0..9 {
            let v = grid[r][c];
            if v == 0 { continue; }
            for cc in 0..9 {
                if cc != c && grid[r][cc] == v {
                    conflicts.push((r, c, v));
                    break;
                }
            }
            for rr in 0..9 {
                if rr != r && grid[rr][c] == v {
                    if !conflicts.iter().any(|(cr, cc, _)| *cr == r && *cc == c) {
                        conflicts.push((r, c, v));
                    }
                    break;
                }
            }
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

// WASM API
#[wasm_bindgen]
pub fn solve(grid: &[u8]) -> Option<Vec<u8>> {
    if grid.len() != 81 {
        return None;
    }
    let mut g = [0u8; 81];
    g.copy_from_slice(grid);
    solve_native(&g).map(|s| s.to_vec())
}

#[wasm_bindgen]
pub fn hint(grid: &[u8]) -> Option<JsValue> {
    if grid.len() != 81 {
        return None;
    }
    let mut g = [0u8; 81];
    g.copy_from_slice(grid);
    hint_native(&g).map(|(row, col, value)| {
        let obj = js_sys::Object::new();
        js_sys::Reflect::set(&obj, &JsValue::from_str("row"), &JsValue::from_f64(row as f64)).unwrap();
        js_sys::Reflect::set(&obj, &JsValue::from_str("col"), &JsValue::from_f64(col as f64)).unwrap();
        js_sys::Reflect::set(&obj, &JsValue::from_str("value"), &JsValue::from_f64(value as f64)).unwrap();
        JsValue::from(obj)
    })
}

#[wasm_bindgen]
pub fn check(grid: &[u8]) -> JsValue {
    if grid.len() != 81 {
        let obj = js_sys::Object::new();
        js_sys::Reflect::set(&obj, &JsValue::from_str("valid"), &JsValue::from_bool(false)).unwrap();
        js_sys::Reflect::set(&obj, &JsValue::from_str("message"), &JsValue::from_str("Invalid input")).unwrap();
        return JsValue::from(obj);
    }
    let mut g = [0u8; 81];
    g.copy_from_slice(grid);
    let (valid, conflicts) = check_native(&g);
    let obj = js_sys::Object::new();
    js_sys::Reflect::set(&obj, &JsValue::from_str("valid"), &JsValue::from_bool(valid)).unwrap();
    let arr = js_sys::Array::new();
    for (r, c, v) in conflicts {
        let item = js_sys::Array::new();
        item.push(&JsValue::from_f64(r as f64));
        item.push(&JsValue::from_f64(c as f64));
        item.push(&JsValue::from_f64(v as f64));
        arr.push(&item);
    }
    js_sys::Reflect::set(&obj, &JsValue::from_str("conflicts"), &arr).unwrap();
    let empty = g.iter().any(|&v| v == 0);
    let message = if valid {
        if empty { "No conflicts so far. Keep going!" } else { "Correct! Puzzle solved!" }
    } else {
        "Conflicts found"
    };
    js_sys::Reflect::set(&obj, &JsValue::from_str("message"), &JsValue::from_str(message)).unwrap();
    JsValue::from(obj)
}
