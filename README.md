# sat-solver

A SAT solver in Rust using the **CDCL** (Conflict-Driven Clause Learning) algorithm with watched literals, plus a Sudoku solver with CLI, server, and **WebAssembly** frontend.

## Building

```bash
cargo build --release
```

## CLI Mode

```bash
cargo run --release
```

Interactive terminal Sudoku with colored output.

## Web UI (WebAssembly)

The solver runs entirely in the browser as WebAssembly — no server needed.

**1. Build the WASM module:**

```bash
wasm-pack build --target web --release --out-dir web/pkg
```

**2. Serve the web directory:**

```bash
cd web
python3 -m http.server 8080
```

Or with Node.js:

```bash
cd web
npm install
npx vite preview
```

**3. Open** `http://localhost:8080`

### Web UI Features

- Click cells and use the number pad or keyboard (1-9, Backspace to erase)
- Arrow keys to navigate
- **Solve** — fills the entire board using the SAT solver (runs in WASM)
- **Hint** — reveals one cell at a time
- **Check** — validates your solution and highlights errors
- **Reset** — start over

## Project Structure

```
src/
├── lib.rs       # Library + WASM exports
├── main.rs      # CLI frontend + server mode
├── cnf.rs       # CNF formula representation
├── solver.rs    # CDCL SAT solver with watched literals
├── server.rs    # HTTP server (optional)
└── sudoku.rs    # Sudoku-to-CNF encoder
web/
├── index.html   # Web UI
├── main.js      # Game logic (calls WASM)
├── style.css    # Dark theme styling
├── pkg/         # Generated WASM output
├── vite.config.js
└── package.json
```

## How It Works

The Sudoku puzzle is encoded as a CNF formula:
- **729 boolean variables**: `x(r,c,n)` means cell (r,c) contains number n
- **~11,766 clauses** encoding: one value per cell, unique values per row/column/box, plus givens as unit clauses

The CDCL solver finds a satisfying assignment which is decoded back into the solved grid.

### Solver Architecture

- **Watched literals** — each clause watches 2 literals, only inspects clauses when a watched literal becomes false
- **Unit propagation** via a trail queue
- **1-UIP conflict analysis** — learns clauses from conflicts to avoid repeating mistakes
- **Non-chronological backtracking** — jumps back to the relevant decision level

### WASM

The solver compiles to ~35KB of WebAssembly using `wasm-bindgen`. The entire SAT solving runs client-side — no network calls needed.
