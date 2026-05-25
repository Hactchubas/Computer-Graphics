import { initGL } from '../core/gl.js';
import { Socket } from '../core/socket.js';
import { Renderer } from '../core/renderer.js';
import { createProgram, loadShader } from '../gpu/shader.js';
import { Texture } from '../gpu/texture.js';
import { QuadBuffer } from '../gpu/buffer.js';

// ── Definição das opções por ferramenta ──
// `paramName` é o nome do campo enviado ao backend (algorithm ou mode).
const TOOLS = {
    line: {
        action: 'canvas_draw_line',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'bresenham', label: 'Bresenham' },
            { value: 'dda', label: 'DDA' },
            { value: 'horizontal', label: 'Horizontal' },
            { value: 'vertical', label: 'Vertical' },
        ],
    },
    rectangle: {
        action: 'canvas_draw_rectangle',
        paramName: 'mode',
        title: 'Modo',
        options: [
            { value: 'outline', label: 'Borda' },
            { value: 'filled', label: 'Preenchido' },
        ],
    },
    circle: {
        action: 'canvas_draw_circle',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'bresenham', label: 'Bresenham' },
            { value: 'angular', label: 'Angular (polar)' },
        ],
    },
    ellipse: {
        action: 'canvas_draw_ellipse',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'bresenham', label: 'Bresenham' },
            { value: 'general', label: 'Geral (paramétrico)' },
        ],
    },
};

const TOOL_KEYS = { l: 'line', r: 'rectangle', c: 'circle', e: 'ellipse' };
const IDLE_STATUS = 'clique e arraste para desenhar';

function hexToRgba(hex) {
    const m = hex.match(/^#([0-9a-f]{6})$/i);
    if (!m) return [0, 0, 0, 255];
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 0xff, (n >> 8) & 0xff, n & 0xff, 255];
}

function dist(ax, ay, bx, by) {
    const dx = bx - ax;
    const dy = by - ay;
    return Math.round(Math.sqrt(dx * dx + dy * dy));
}

async function main() {
    const { gl, canvas } = initGL('canvas');

    const vertSrc = await loadShader('/shaders/quad.vert');
    const fragSrc = await loadShader('/shaders/texture.frag');
    const program = createProgram(gl, vertSrc, fragSrc);

    const texture = new Texture(gl);
    const quadBuffer = new QuadBuffer(gl, program);
    const renderer = new Renderer(gl, program, texture, quadBuffer);

    // ── Connection indicator & FPS ──
    const dot = document.getElementById('status');
    const fpsEl = document.getElementById('fps');
    let frames = 0;
    let lastT = performance.now();

    // ── Refs ──
    const wInput = document.getElementById('canvasW');
    const hInput = document.getElementById('canvasH');
    const bgInput = document.getElementById('bgColor');
    const fgInput = document.getElementById('fgColor');
    const fgLabel = document.getElementById('fgLabel');
    const initBtn = document.getElementById('initBtn');
    const clearBtn = document.getElementById('clearBtn');
    const optionsTitle = document.getElementById('optionsTitle');
    const optionsRadios = document.getElementById('optionsRadios');
    const statusPill = document.getElementById('statusPill');
    const coordEl = document.getElementById('coord');
    const toolBtns = document.querySelectorAll('.tool-btn');

    // ── State ──
    let canvasW = parseInt(wInput.value, 10);
    let canvasH = parseInt(hInput.value, 10);
    let initialized = false;
    let currentTool = 'line';
    let currentOption = TOOLS.line.options[0].value;

    // Drag state
    let dragging = false;
    let dragStart = null;     // { x, y } no grid
    let dragLast = null;      // { x, y } no grid (último ponto enviado em preview)
    let pendingCoords = null; // { x, y } a enviar quando a resposta chegar
    let previewInFlight = false;

    // ── Socket ──
    const socket = new Socket(`ws://${location.host}/ws`, (frame) => {
        renderer.render(frame);
        frames++;
        previewInFlight = false;
        // Se houve mais movimento enquanto esperávamos, dispara o último agora
        if (dragging && pendingCoords) {
            const p = pendingCoords;
            pendingCoords = null;
            sendPreview(p.x, p.y);
        }
    });

    setInterval(() => {
        const on = socket.ws && socket.ws.readyState === WebSocket.OPEN;
        dot.className = on ? 'status-dot connected' : 'status-dot';
        const now = performance.now();
        const elapsed = (now - lastT) / 1000;
        fpsEl.textContent = `${Math.round(frames / elapsed)} fps`;
        frames = 0;
        lastT = now;
    }, 500);

    // ── Helpers ──
    function setStatus(text, active = false) {
        statusPill.textContent = text;
        statusPill.classList.toggle('active', active);
    }

    function applyAspect() {
        canvas.style.aspectRatio = `${canvasW} / ${canvasH}`;
    }

    function updateFgLabel() {
        const [r, g, b] = hexToRgba(fgInput.value);
        fgLabel.textContent = `rgb(${r}, ${g}, ${b})`;
    }

    function refreshRadioChecked() {
        optionsRadios.querySelectorAll('label').forEach((lbl) => {
            const input = lbl.querySelector('input');
            lbl.classList.toggle('checked', input.checked);
        });
    }

    function rebuildOptions() {
        const tool = TOOLS[currentTool];
        optionsTitle.textContent = tool.title;
        optionsRadios.innerHTML = '';

        for (const opt of tool.options) {
            const id = `opt_${currentTool}_${opt.value}`;
            const lbl = document.createElement('label');
            lbl.htmlFor = id;
            const input = document.createElement('input');
            input.type = 'radio';
            input.name = 'tool-option';
            input.id = id;
            input.value = opt.value;
            if (opt.value === currentOption) input.checked = true;
            input.addEventListener('change', () => {
                if (input.checked) {
                    currentOption = opt.value;
                    refreshRadioChecked();
                }
            });
            const txt = document.createElement('span');
            txt.textContent = opt.label;
            lbl.appendChild(input);
            lbl.appendChild(txt);
            optionsRadios.appendChild(lbl);
        }

        refreshRadioChecked();
    }

    function selectTool(name) {
        if (!TOOLS[name]) return;
        currentTool = name;
        currentOption = TOOLS[name].options[0].value;
        toolBtns.forEach((b) => b.classList.toggle('active', b.dataset.tool === name));
        rebuildOptions();
        cancelDrag(false);
    }

    function buildDrawParams(p1, p2, color, preview) {
        const tool = TOOLS[currentTool];
        const params = { [tool.paramName]: currentOption, color, preview };
        if (currentTool === 'circle') {
            // p1 = centro, p2 = ponto na borda
            params.cx = p1.x;
            params.cy = p1.y;
            params.r = dist(p1.x, p1.y, p2.x, p2.y);
        } else if (currentTool === 'ellipse') {
            // p1 e p2 são cantos opostos do bounding box
            params.cx = Math.round((p1.x + p2.x) / 2);
            params.cy = Math.round((p1.y + p2.y) / 2);
            params.rx = Math.round(Math.abs(p2.x - p1.x) / 2);
            params.ry = Math.round(Math.abs(p2.y - p1.y) / 2);
        } else {
            params.x0 = p1.x;
            params.y0 = p1.y;
            params.x1 = p2.x;
            params.y1 = p2.y;
        }
        return params;
    }

    function sendPreview(x, y) {
        if (!dragging || !dragStart) return;
        const color = hexToRgba(fgInput.value);
        const params = buildDrawParams(dragStart, { x, y }, color, true);
        previewInFlight = true;
        dragLast = { x, y };
        socket.send(TOOLS[currentTool].action, params);
    }

    function sendCommit(x, y) {
        const color = hexToRgba(fgInput.value);
        const params = buildDrawParams(dragStart, { x, y }, color, false);
        socket.send(TOOLS[currentTool].action, params);
    }

    function cancelDrag(refreshFromBackend) {
        const wasDragging = dragging;
        dragging = false;
        dragStart = null;
        dragLast = null;
        pendingCoords = null;
        if (wasDragging && refreshFromBackend && initialized) {
            socket.send('canvas_refresh', {});
        }
        setStatus(initialized ? IDLE_STATUS : 'crie um canvas para começar');
    }

    // ── Wire-up controles ──
    toolBtns.forEach((btn) => {
        btn.addEventListener('click', () => selectTool(btn.dataset.tool));
    });

    fgInput.addEventListener('input', updateFgLabel);
    updateFgLabel();

    initBtn.addEventListener('click', () => {
        canvasW = Math.max(1, parseInt(wInput.value, 10) || 1);
        canvasH = Math.max(1, parseInt(hInput.value, 10) || 1);
        applyAspect();
        renderer.setGridSize(canvasW, canvasH);
        socket.send('canvas_init', {
            width: canvasW,
            height: canvasH,
            bg: hexToRgba(bgInput.value),
        });
        initialized = true;
        cancelDrag(false);
    });

    clearBtn.addEventListener('click', () => {
        if (!initialized) return;
        socket.send('canvas_clear', { color: hexToRgba(bgInput.value) });
        cancelDrag(false);
    });

    // ── Canvas drag interaction ──
    function mouseToGrid(e) {
        const rect = canvas.getBoundingClientRect();
        const gx = Math.floor(((e.clientX - rect.left) / rect.width) * canvasW);
        const gy = Math.floor(((e.clientY - rect.top) / rect.height) * canvasH);
        return [
            Math.max(0, Math.min(canvasW - 1, gx)),
            Math.max(0, Math.min(canvasH - 1, gy)),
        ];
    }

    canvas.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        if (!initialized) {
            setStatus('crie um canvas primeiro');
            return;
        }
        const [x, y] = mouseToGrid(e);
        dragging = true;
        dragStart = { x, y };
        dragLast = { x, y };
        sendPreview(x, y);
        setStatus(`arraste — ${currentTool}`, true);
        e.preventDefault();
    });

    // mousemove/up no window pra continuar funcionando se o cursor sair do canvas
    window.addEventListener('mousemove', (e) => {
        const [x, y] = mouseToGrid(e);
        coordEl.textContent = `(${x}, ${y})`;

        if (!dragging) return;
        if (dragLast && dragLast.x === x && dragLast.y === y) return;

        if (previewInFlight) {
            pendingCoords = { x, y };
        } else {
            sendPreview(x, y);
        }
    });

    window.addEventListener('mouseup', (e) => {
        if (!dragging || e.button !== 0) return;
        const [x, y] = mouseToGrid(e);
        sendCommit(x, y);
        dragging = false;
        dragStart = null;
        dragLast = null;
        pendingCoords = null;
        setStatus(IDLE_STATUS);
    });

    canvas.addEventListener('mouseleave', () => {
        if (!dragging) coordEl.textContent = '';
    });

    // ── Keyboard shortcuts ──
    window.addEventListener('keydown', (e) => {
        if (e.target.tagName === 'INPUT') return;
        const k = e.key.toLowerCase();
        if (TOOL_KEYS[k]) {
            selectTool(TOOL_KEYS[k]);
        } else if (e.key === 'Escape' && dragging) {
            cancelDrag(true);
        }
    });

    // ── Estado inicial ──
    applyAspect();
    rebuildOptions();
    setStatus('crie um canvas para começar');
}

main().catch(console.error);
