import init, { solve, hint, check } from './pkg/sat_solver.js'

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
let wasmReady = false

const boardEl = document.getElementById('board')
const statusEl = document.getElementById('status')

async function initWasm() {
  setStatus('Loading solver...', '')
  try {
    await init()
    wasmReady = true
    setStatus('')
  } catch (e) {
    setStatus('Failed to load WASM: ' + e.message, 'error')
  }
}

function render() {
  boardEl.innerHTML = ''
  for (let i = 0; i < 81; i++) {
    const cell = document.createElement('div')
    cell.className = 'cell'
    if (given[i]) cell.classList.add('given')
    else if (board[i] !== 0) cell.classList.add('user-input')
    if (i === selected) cell.classList.add('selected')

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
  return new Uint8Array(board)
}

async function doSolve() {
  if (!wasmReady) { setStatus('Solver not loaded', 'error'); return }
  setStatus('Solving...', '')
  await new Promise(r => setTimeout(r, 50))
  try {
    const result = solve(getGrid())
    if (result) {
      board = Array.from(result)
      given = INITIAL.map(v => v !== 0)
      selected = -1
      render()
      setStatus('Solved!', 'success')
    } else {
      setStatus('No solution exists', 'error')
    }
  } catch (e) {
    setStatus('Error: ' + e.message, 'error')
  }
}

async function doHint() {
  if (!wasmReady) { setStatus('Solver not loaded', 'error'); return }
  setStatus('Thinking...', '')
  await new Promise(r => setTimeout(r, 50))
  try {
    const result = hint(getGrid())
    if (result) {
      const idx = (result.row - 1) * 9 + (result.col - 1)
      board[idx] = result.value
      selected = idx
      render()
      setStatus(`Hint: row ${result.row}, col ${result.col} = ${result.value}`, 'success')
    } else {
      setStatus('No solution exists', 'error')
    }
  } catch (e) {
    setStatus('Error: ' + e.message, 'error')
  }
}

function doCheck() {
  if (!wasmReady) { setStatus('Solver not loaded', 'error'); return }
  const result = check(getGrid())
  const cells = boardEl.querySelectorAll('.cell')
  cells.forEach(c => c.classList.remove('error'))

  if (result.valid) {
    setStatus(result.message, 'success')
  } else {
    setStatus(result.message, 'error')
    if (result.conflicts) {
      for (const [r, c] of result.conflicts) {
        cells[r * 9 + c].classList.add('error')
      }
    }
  }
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

document.getElementById('numberPad').addEventListener('click', (e) => {
  const btn = e.target.closest('button')
  if (!btn) return
  placeNumber(parseInt(btn.dataset.num))
})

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

document.getElementById('solveBtn').addEventListener('click', doSolve)
document.getElementById('hintBtn').addEventListener('click', doHint)
document.getElementById('checkBtn').addEventListener('click', doCheck)
document.getElementById('resetBtn').addEventListener('click', reset)

initWasm().then(() => render())
