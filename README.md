# sat-solver

A SAT solver in Rust using the **CDCL** (Conflict-Driven Clause Learning) algorithm with watched literals, plus a Sudoku solver with both CLI and web UI.

## Building

```bash
cargo build --release
```

## CLI Mode

```bash
cargo run --release
```

Interactive terminal Sudoku with colored output. Commands:

| Command | Description |
|---|---|
| `<row> <col> <num>` | Place number (e.g. `3 5 4`) |
| `<row> <col> 0` | Clear cell |
| `solve` | Solve the puzzle |
| `check` | Validate your board |
| `hint` | Fill one cell with the answer |
| `reset` | Reset to initial puzzle |
| `quit` | Exit |

## Web UI

**1. Start the server:**

```bash
cargo run --release -- --server
```

The server starts on `http://127.0.0.1:8080` and serves the web UI directly.

**2. Open in browser:**

Navigate to `http://127.0.0.1:8080` — no separate frontend build needed.

Alternatively, if you have Node.js installed, you can run the Vite dev server:

```bash
cd web
npm install
npm run dev
```

### Web UI Features

- Click cells and use the number pad or keyboard (1-9, Backspace to erase)
- Arrow keys to navigate
- **Solve** — fills the entire board using the SAT solver
- **Hint** — reveals one cell at a time
- **Check** — validates your solution and highlights errors
- **Reset** — start over

## Project Structure

```
src/
├── main.rs      # CLI frontend + server mode
├── cnf.rs       # CNF formula representation
├── solver.rs    # CDCL SAT solver with watched literals
├── server.rs    # HTTP server for web UI
└── sudoku.rs    # Sudoku-to-CNF encoder
web/
├── index.html   # Web UI
├── main.js      # Game logic
├── style.css    # Dark theme styling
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
