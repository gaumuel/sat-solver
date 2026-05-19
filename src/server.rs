use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use sat_solver::solver::Solver;
use sat_solver::sudoku::SudokuEncoder;

pub fn run_server(port: u16) {
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr).expect("Failed to bind to address");
    println!("Server listening on http://{}", addr);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(e) = handle_connection(stream) {
                        eprintln!("Error: {}", e);
                    }
                });
            }
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }
}

fn handle_connection(mut stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf)?;
    let request = String::from_utf8_lossy(&buf[..n]);

    let first_line = request.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }

    let method = parts[0];
    let path = parts[1];

    // Parse Content-Length
    let content_length: usize = request
        .lines()
        .find(|l| l.to_lowercase().starts_with("content-length:"))
        .and_then(|l| l.split(':').nth(1))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);

    // Extract body (after \r\n\r\n)
    let body_start = request.find("\r\n\r\n").map(|p| p + 4)
        .or_else(|| request.find("\n\n").map(|p| p + 2))
        .unwrap_or(request.len());

    // If we haven't read the full body yet, read more
    let mut full_body = request[body_start..].to_string();
    while full_body.len() < content_length {
        let mut extra = [0u8; 4096];
        let m = stream.read(&mut extra)?;
        if m == 0 { break; }
        full_body.push_str(&String::from_utf8_lossy(&extra[..m]));
    }
    let body = &full_body[..content_length.min(full_body.len())];

    let response = match (method, path) {
        ("POST", "/solve") => handle_solve(body),
        ("POST", "/hint") => handle_hint(body),
        ("POST", "/check") => handle_check(body),
        ("GET", "/") => serve_index(),
        ("GET", p) if p.ends_with(".js") || p.ends_with(".css") || p.ends_with(".svg") => serve_static(p),
        ("OPTIONS", _) => (200, "text/plain", String::new()),
        _ => (404, "application/json", r#"{"error":"not found"}"#.to_string()),
    };

    let status_text = match response.0 {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        _ => "OK",
    };

    let http_response = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: POST, GET, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\nConnection: close\r\n\r\n{}",
        response.0, status_text, response.1, response.2.len(), response.2
    );

    stream.write_all(http_response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn parse_grid(body: &str) -> Result<[[u8; 9]; 9], String> {
    let text = body.trim();
    // Find the JSON array in the body (skip any HTTP artifacts)
    let start = text.find('[').ok_or("No JSON array found")?;
    let end = text.rfind(']').ok_or("No JSON array found")?;
    let text = &text[start..=end];

    let inner = &text[1..text.len() - 1];
    let mut values = Vec::new();
    for part in inner.split(',') {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let v: u8 = trimmed.parse().map_err(|e: std::num::ParseIntError| e.to_string())?;
        values.push(v);
    }
    if values.len() != 81 {
        return Err(format!("Expected 81 values, got {}", values.len()));
    }
    let mut grid = [[0u8; 9]; 9];
    for i in 0..81 {
        grid[i / 9][i % 9] = values[i];
    }
    Ok(grid)
}

fn handle_solve(body: &str) -> (u16, &'static str, String) {
    let grid = match parse_grid(body) {
        Ok(g) => g,
        Err(e) => return (400, "application/json", format!(r#"{{"error":"{}"}}"#, e)),
    };

    let cnf = SudokuEncoder::encode(&grid);
    let mut solver = Solver::new(&cnf);
    match solver.solve() {
        Some(model) => {
            let solution = SudokuEncoder::decode(&model);
            let flat: Vec<u8> = solution.iter().flat_map(|r| r.iter()).copied().collect();
            let json = format!("[{}]", flat.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","));
            (200, "application/json", json)
        }
        None => (200, "application/json", r#"{"error":"no solution"}"#.to_string()),
    }
}

fn handle_hint(body: &str) -> (u16, &'static str, String) {
    let grid = match parse_grid(body) {
        Ok(g) => g,
        Err(e) => return (400, "application/json", format!(r#"{{"error":"{}"}}"#, e)),
    };

    let cnf = SudokuEncoder::encode(&grid);
    let mut solver = Solver::new(&cnf);
    match solver.solve() {
        Some(model) => {
            let solution = SudokuEncoder::decode(&model);
            for r in 0..9 {
                for c in 0..9 {
                    if grid[r][c] == 0 {
                        let json = format!(r#"{{"row":{},"col":{},"value":{}}}"#, r + 1, c + 1, solution[r][c]);
                        return (200, "application/json", json);
                    }
                }
            }
            (200, "application/json", r#"{"error":"board is full"}"#.to_string())
        }
        None => (200, "application/json", r#"{"error":"no solution"}"#.to_string()),
    }
}

fn handle_check(body: &str) -> (u16, &'static str, String) {
    let grid = match parse_grid(body) {
        Ok(g) => g,
        Err(e) => return (400, "application/json", format!(r#"{{"error":"{}"}}"#, e)),
    };

    let empty = grid.iter().any(|row| row.iter().any(|&v| v == 0));
    if empty {
        return (200, "application/json", r#"{"valid":false,"message":"Fill all cells first"}"#.to_string());
    }

    if verify_solution(&grid) {
        (200, "application/json", r#"{"valid":true,"message":"Correct!"}"#.to_string())
    } else {
        (200, "application/json", r#"{"valid":false,"message":"Something is wrong"}"#.to_string())
    }
}

fn verify_solution(grid: &[[u8; 9]; 9]) -> bool {
    for r in 0..9 {
        let mut seen = [false; 10];
        for c in 0..9 {
            let v = grid[r][c] as usize;
            if v == 0 || seen[v] { return false; }
            seen[v] = true;
        }
    }
    for c in 0..9 {
        let mut seen = [false; 10];
        for r in 0..9 {
            let v = grid[r][c] as usize;
            if v == 0 || seen[v] { return false; }
            seen[v] = true;
        }
    }
    for br in 0..3 {
        for bc in 0..3 {
            let mut seen = [false; 10];
            for dr in 0..3 {
                for dc in 0..3 {
                    let v = grid[br * 3 + dr][bc * 3 + dc] as usize;
                    if v == 0 || seen[v] { return false; }
                    seen[v] = true;
                }
            }
        }
    }
    true
}

fn serve_static(path: &str) -> (u16, &'static str, String) {
    let file_path = format!("web{}", path);
    let content = match std::fs::read_to_string(&file_path) {
        Ok(c) => c,
        Err(_) => return (404, "application/json", r#"{"error":"not found"}"#.to_string()),
    };

    let mime = if path.ends_with(".js") {
        "application/javascript"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "text/plain"
    };

    (200, mime, content)
}

fn serve_index() -> (u16, &'static str, String) {
    match std::fs::read_to_string("web/index.html") {
        Ok(c) => (200, "text/html", c),
        Err(_) => (500, "text/plain", "index.html not found".to_string()),
    }
}
