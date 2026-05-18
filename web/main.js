const INITIAL = [
  5,3,0,0,7,0,0,0,0,
  6,0,0,1,9,5,0,0,0,
  0,9,8,0,0,0,0,6,0,
  8,0,0,0,6,0,0,0,3,
  4,0,0,8,0,3,0,0,1,
  7,0,0,0,2,0,0,0,6,
  0,6,0,0,0,0,2,8,0,
  0,0,0,4,1,9,0,0,5,
  0,0,0,0,8,0,0,7,9,
]

let board = [...INITIAL]
let given = INITIAL.map(v => v !== 0)
let selected = -1

const boardEl = document.getElementById('board')
const statusEl = document.getElementById('status')

function render() {
  boardEl.innerHTML = ''
  for (let i = 0; i < 81; i++) {
    const cell = document.createElement('div')
    cell.className = 'cell'
    if (given[i]) cell.classList.add('given')
    else if (board[i] !== 0) cell.classList.add('user-input')
    if (i === selected) cell.classList.add('selected')

    // Highlight same number
    if (selected >= 0 && board[selected] !== 0 && board[i] === board[selected] && i !== selected) {
      cell.classList.add('highlight')
    }

    cell.textContent = board[i] !== 0 ? board[i] : ''
    cell.addEventListener('click', () => {
      selected = i
      render()
    })
    boardEl.appendChild(cell)
  }
}

function setStatus(msg, type = '') {
  statusEl.textContent = msg
  statusEl.className = 'status' + (type ? ' ' + type : '')
}

function getGrid() {
  return board
}

async function api(endpoint, data) {
  const res = await fetch(endpoint, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(data).replace(/\s/g, ''),
  })
  return res.json()
}

async function solve() {
  setStatus('Solving...', '')
  try {
    const result = await api('/solve', getGrid())
    if (result.error) {
      setStatus(result.error, 'error')
    } else {
      board = result
      given = INITIAL.map(v => v !== 0)
      selected = -1
      render()
      setStatus('Solved!', 'success')
    }
  } catch (e) {
    setStatus('Server not running. Start with: cargo run --release -- --server', 'error')
  }
}

async function hint() {
  setStatus('Thinking...', '')
  try {
    const grid = getGrid()
    const result = await api('/hint', grid)
    if (result.error) {
      setStatus(result.error, 'error')
    } else {
      const idx = (result.row - 1) * 9 + (result.col - 1)
      board[idx] = result.value
      selected = idx
      render()
      setStatus(`Hint: row ${result.row}, col ${result.col} = ${result.value}`, 'success')
    }
  } catch (e) {
    setStatus('Server error: ' + e.message, 'error')
  }
}

async function check() {
  const conflicts = findConflicts()
  if (conflicts.length === 0) {
    const empty = board.some(v => v === 0)
    if (empty) {
      setStatus('No conflicts so far. Keep going!', 'success')
    } else {
      setStatus('Correct! Puzzle solved!', 'success')
    }
  } else {
    setStatus(`${conflicts.length} conflict(s) found`, 'error')
    const cells = boardEl.querySelectorAll('.cell')
    cells.forEach(c => c.classList.remove('error'))
    conflicts.forEach(([r, c]) => {
      cells[r * 9 + c].classList.add('error')
    })
  }
}

function findConflicts() {
  const conflicts = new Set()
  for (let r = 0; r < 9; r++) {
    for (let c = 0; c < 9; c++) {
      const v = board[r * 9 + c]
      if (v === 0) continue
      // Row
      for (let cc = 0; cc < 9; cc++) {
        if (cc !== c && board[r * 9 + cc] === v) conflicts.add(`${r},${c}`)
      }
      // Col
      for (let rr = 0; rr < 9; rr++) {
        if (rr !== r && board[rr * 9 + c] === v) conflicts.add(`${r},${c}`)
      }
      // Box
      const br = Math.floor(r / 3) * 3
      const bc = Math.floor(c / 3) * 3
      for (let dr = 0; dr < 3; dr++) {
        for (let dc = 0; dc < 3; dc++) {
          const ri = br + dr, ci = bc + dc
          if ((ri !== r || ci !== c) && board[ri * 9 + ci] === v) conflicts.add(`${r},${c}`)
        }
      }
    }
  }
  return Array.from(conflicts).map(s => s.split(',').map(Number))
}

function reset() {
  board = [...INITIAL]
  selected = -1
  render()
  setStatus('')
}

function placeNumber(num) {
  if (selected < 0 || given[selected]) return
  board[selected] = num
  render()
}

// Number pad
document.getElementById('numberPad').addEventListener('click', (e) => {
  const btn = e.target.closest('button')
  if (!btn) return
  placeNumber(parseInt(btn.dataset.num))
})

// Keyboard
document.addEventListener('keydown', (e) => {
  if (e.key >= '1' && e.key <= '9') {
    placeNumber(parseInt(e.key))
  } else if (e.key === '0' || e.key === 'Backspace' || e.key === 'Delete') {
    placeNumber(0)
  } else if (e.key === 'ArrowUp' && selected >= 9) {
    selected -= 9; render()
  } else if (e.key === 'ArrowDown' && selected < 72) {
    selected += 9; render()
  } else if (e.key === 'ArrowLeft' && selected % 9 > 0) {
    selected -= 1; render()
  } else if (e.key === 'ArrowRight' && selected % 9 < 8) {
    selected += 1; render()
  }
})

// Action buttons
document.getElementById('solveBtn').addEventListener('click', solve)
document.getElementById('hintBtn').addEventListener('click', hint)
document.getElementById('checkBtn').addEventListener('click', check)
document.getElementById('resetBtn').addEventListener('click', reset)

// Initial render
render()
