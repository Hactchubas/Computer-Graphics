// ── Editor de Pixels (p5.js) ─────────────────────────────────────────
// Cada "pixel" ocupa CELL x CELL pixels na tela.
// Copie este arquivo inteiro no editor do p5.js e funciona igual.

const CELL = 20;
const COLS = 30;
const ROWS = 30;

let grid;       // array 2D de cores [r, g, b]
let curColor;   // cor atual do pincel

const PALETTE = {
  '1': [230, 230, 240], // branco
  '2': [255, 60, 60],   // vermelho
  '3': [60, 200, 60],   // verde
  '4': [60, 100, 255],  // azul
  '5': [255, 200, 40],  // amarelo
  '6': [200, 60, 255],  // roxo
  '7': [12, 12, 20],    // apagar (fundo)
};

// ── Métodos obrigatórios ─────────────────────────────────────────────

function clearGrid() {
  grid = [];
  for (let y = 0; y < ROWS; y++) {
    grid[y] = [];
    for (let x = 0; x < COLS; x++) {
      grid[y][x] = [12, 12, 20];
    }
  }
}

function setPixel(x, y, col) {
  if (x >= 0 && x < COLS && y >= 0 && y < ROWS) {
    grid[y][x] = col;
  }
}

function getPixel(x, y) {
  if (x >= 0 && x < COLS && y >= 0 && y < ROWS) {
    return grid[y][x];
  }
  return null;
}

function display() {
  for (let y = 0; y < ROWS; y++) {
    for (let x = 0; x < COLS; x++) {
      const c = grid[y][x];
      fill(c[0], c[1], c[2]);
      noStroke();
      rect(x * CELL, y * CELL, CELL, CELL);
    }
  }

  // grid lines
  stroke(40, 40, 55);
  strokeWeight(1);
  for (let x = 0; x <= COLS; x++) line(x * CELL, 0, x * CELL, ROWS * CELL);
  for (let y = 0; y <= ROWS; y++) line(0, y * CELL, COLS * CELL, y * CELL);
}

// ── p5.js lifecycle ──────────────────────────────────────────────────

function setup() {
  createCanvas(COLS * CELL, ROWS * CELL);
  curColor = PALETTE['1'].slice();
  clearGrid();
  updatePreview();
}

function draw() {
  display();
  updateCoord();
}

// ── Interação ────────────────────────────────────────────────────────

function paint() {
  const gx = floor(mouseX / CELL);
  const gy = floor(mouseY / CELL);
  setPixel(gx, gy, curColor.slice());
}

function mousePressed() {
  if (mouseX >= 0 && mouseX < width && mouseY >= 0 && mouseY < height) {
    if (mouseButton === RIGHT) {
      const gx = floor(mouseX / CELL);
      const gy = floor(mouseY / CELL);
      const picked = getPixel(gx, gy);
      if (picked) {
        curColor = picked.slice();
        updatePreview();
        syncActiveBtn();
      }
    } else {
      paint();
    }
  }
}

function mouseDragged() {
  if (mouseX >= 0 && mouseX < width && mouseY >= 0 && mouseY < height) {
    if (mouseButton === LEFT) paint();
  }
}

function keyPressed() {
  if (PALETTE[key]) {
    curColor = PALETTE[key].slice();
    updatePreview();
    syncActiveBtn();
  }
  if (key === 'c' || key === 'C') {
    clearGrid();
  }
}

// ── Legend sync ───────────────────────────────────────────────────────

function updatePreview() {
  const preview = document.getElementById('color-preview');
  const label = document.getElementById('color-label');
  if (preview) preview.style.background = `rgb(${curColor[0]},${curColor[1]},${curColor[2]})`;
  if (label) label.textContent = `rgb(${curColor[0]}, ${curColor[1]}, ${curColor[2]})`;
}

function syncActiveBtn() {
  document.querySelectorAll('.palette-btn').forEach(btn => {
    const r = +btn.dataset.r, g = +btn.dataset.g, b = +btn.dataset.b;
    const match = curColor[0] === r && curColor[1] === g && curColor[2] === b;
    btn.classList.toggle('active', match);
  });
}

function updateCoord() {
  const el = document.getElementById('coord');
  if (!el) return;
  const gx = floor(mouseX / CELL);
  const gy = floor(mouseY / CELL);
  if (gx >= 0 && gx < COLS && gy >= 0 && gy < ROWS) {
    const c = getPixel(gx, gy);
    el.textContent = `(${gx}, ${gy})  rgb(${c[0]}, ${c[1]}, ${c[2]})`;
  } else {
    el.textContent = '';
  }
}

// ── Palette clicks & clear button ────────────────────────────────────

document.querySelectorAll('.palette-btn').forEach(btn => {
  btn.addEventListener('click', () => {
    curColor = [+btn.dataset.r, +btn.dataset.g, +btn.dataset.b];
    updatePreview();
    syncActiveBtn();
  });
});

document.addEventListener('contextmenu', e => {
  if (e.target.tagName === 'CANVAS') e.preventDefault();
});
