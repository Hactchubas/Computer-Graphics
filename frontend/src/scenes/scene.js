import { initGL } from '../core/gl.js';
import { Socket } from '../core/socket.js';
import { Renderer } from '../core/renderer.js';
import { createProgram, loadShader } from '../gpu/shader.js';
import { Texture } from '../gpu/texture.js';
import { QuadBuffer } from '../gpu/buffer.js';

// ── Definição das ferramentas ────────────────────────────────────────
// `mode` define a interação no canvas:
//   'drag'         — mousedown→mousemove(preview)→mouseup(commit)
//   'single_click' — clique único; mousedown commita direto
//   'polygon'      — cliques acumulam vértices; Enter fecha; Esc cancela
const TOOLS = {
    line: {
        mode: 'drag',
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
        mode: 'drag',
        action: 'canvas_draw_rectangle',
        paramName: 'mode',
        title: 'Modo',
        options: [
            { value: 'outline', label: 'Borda' },
            { value: 'filled', label: 'Preenchido' },
        ],
    },
    circle: {
        mode: 'drag',
        action: 'canvas_draw_circle',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'bresenham', label: 'Bresenham' },
            { value: 'angular', label: 'Angular (polar)' },
        ],
    },
    ellipse: {
        mode: 'drag',
        action: 'canvas_draw_ellipse',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'bresenham', label: 'Bresenham' },
            { value: 'general', label: 'Geral (paramétrico)' },
        ],
    },
    flood: {
        mode: 'single_click',
        action: 'canvas_flood_fill',
        paramName: 'algorithm',
        title: 'Algoritmo',
        options: [
            { value: 'iterative', label: 'Iterativo (pilha)' },
            { value: 'recursive', label: 'Recursivo' },
        ],
    },
    polygon: {
        mode: 'polygon',
        action: 'canvas_scan_line',
        paramName: null,
        title: null,
        options: [],
    },
};

const TOOL_KEYS = {
    l: 'line',
    r: 'rectangle',
    c: 'circle',
    e: 'ellipse',
    f: 'flood',
    p: 'polygon',
};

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

function idleStatusFor(tool) {
    switch (tool.mode) {
        case 'drag': return 'clique e arraste para desenhar';
        case 'single_click': return 'clique no canvas para preencher';
        case 'polygon': return 'clique para vértices · botão direito fecha · Esc cancela';
        default: return '';
    }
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

    // Drag (modo drag)
    let dragging = false;
    let dragStart = null;
    let dragLast = null;
    let pendingDragCoords = null;
    let previewInFlight = false;

    // Polygon (modo polygon)
    let polygonVerts = [];      // [{x,y}, ...]
    let polygonHover = null;    // {x,y} — última posição do mouse para preview
    let pendingPolygonHover = null;
    let polygonPreviewInFlight = false;

    // ── Socket ──
    const socket = new Socket(`ws://${location.host}/ws`, (frame) => {
        renderer.render(frame);
        frames++;
        previewInFlight = false;
        polygonPreviewInFlight = false;
        // dispara o último preview que ficou pendente, se houver
        if (dragging && pendingDragCoords) {
            const p = pendingDragCoords;
            pendingDragCoords = null;
            sendDragPreview(p.x, p.y);
        }
        if (TOOLS[currentTool].mode === 'polygon' && pendingPolygonHover) {
            const p = pendingPolygonHover;
            pendingPolygonHover = null;
            sendPolygonPreview(p.x, p.y);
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

    function setIdleStatus() {
        if (!initialized) {
            setStatus('crie um canvas para começar');
            return;
        }
        setStatus(idleStatusFor(TOOLS[currentTool]));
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
        const section = document.getElementById('optionsSection');
        optionsRadios.innerHTML = '';

        if (!tool.options || tool.options.length === 0) {
            section.style.display = 'none';
            return;
        }
        section.style.display = '';
        optionsTitle.textContent = tool.title;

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

    function resetInteractionState() {
        dragging = false;
        dragStart = null;
        dragLast = null;
        pendingDragCoords = null;
        polygonVerts = [];
        polygonHover = null;
        pendingPolygonHover = null;
    }

    function refreshCanvas() {
        if (initialized) socket.send('canvas_refresh', {});
    }

    function selectTool(name) {
        if (!TOOLS[name]) return;
        const hadActiveInteraction = dragging || polygonVerts.length > 0;
        currentTool = name;
        const opts = TOOLS[name].options;
        currentOption = opts && opts.length > 0 ? opts[0].value : null;
        toolBtns.forEach((b) => b.classList.toggle('active', b.dataset.tool === name));
        rebuildOptions();
        resetInteractionState();
        if (hadActiveInteraction) refreshCanvas();
        setIdleStatus();
    }

    // ── Drag mode (line, rectangle, circle, ellipse) ──

    function buildDragParams(p1, p2, color, preview) {
        const tool = TOOLS[currentTool];
        const params = { [tool.paramName]: currentOption, color, preview };
        if (currentTool === 'circle') {
            params.cx = p1.x;
            params.cy = p1.y;
            params.r = dist(p1.x, p1.y, p2.x, p2.y);
        } else if (currentTool === 'ellipse') {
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

    function sendDragPreview(x, y) {
        if (!dragging || !dragStart) return;
        const color = hexToRgba(fgInput.value);
        const params = buildDragParams(dragStart, { x, y }, color, true);
        previewInFlight = true;
        dragLast = { x, y };
        socket.send(TOOLS[currentTool].action, params);
    }

    function sendDragCommit(x, y) {
        const color = hexToRgba(fgInput.value);
        const params = buildDragParams(dragStart, { x, y }, color, false);
        socket.send(TOOLS[currentTool].action, params);
    }

    // ── Polygon mode (scan line) ──

    function polygonVerticesArray(extraVertex = null) {
        const list = polygonVerts.map(p => [p.x, p.y]);
        if (extraVertex) list.push([extraVertex.x, extraVertex.y]);
        return list;
    }

    function sendPolygonPreview(hoverX, hoverY) {
        if (polygonVerts.length === 0) return;
        const color = hexToRgba(fgInput.value);
        // Mostra arestas + linha-fantasma do último vértice até o cursor.
        // close: false (não fecha enquanto está construindo).
        polygonPreviewInFlight = true;
        socket.send('canvas_draw_polygon', {
            vertices: polygonVerticesArray({ x: hoverX, y: hoverY }),
            color,
            close: false,
            preview: true,
        });
    }

    function commitPolygon() {
        if (polygonVerts.length < 3) {
            setStatus(`mínimo 3 vértices — atual: ${polygonVerts.length}`);
            return;
        }
        const color = hexToRgba(fgInput.value);
        socket.send(TOOLS.polygon.action, {
            vertices: polygonVerticesArray(),
            color,
            preview: false,
        });
        polygonVerts = [];
        polygonHover = null;
        pendingPolygonHover = null;
        setIdleStatus();
    }

    function cancelPolygon() {
        if (polygonVerts.length === 0) return;
        polygonVerts = [];
        polygonHover = null;
        pendingPolygonHover = null;
        refreshCanvas();
        setIdleStatus();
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
        resetInteractionState();
        setIdleStatus();
        initBtn.blur();
    });

    clearBtn.addEventListener('click', () => {
        if (!initialized) return;
        socket.send('canvas_clear', { color: hexToRgba(bgInput.value) });
        resetInteractionState();
        setIdleStatus();
        clearBtn.blur();
    });

    // ── Mapeamento de coordenadas ──
    function mouseToGrid(e) {
        const rect = canvas.getBoundingClientRect();
        const gx = Math.floor(((e.clientX - rect.left) / rect.width) * canvasW);
        const gy = Math.floor(((e.clientY - rect.top) / rect.height) * canvasH);
        return [
            Math.max(0, Math.min(canvasW - 1, gx)),
            Math.max(0, Math.min(canvasH - 1, gy)),
        ];
    }

    // ── Mousedown: inicia drag OU flood OU adiciona vértice ──
    canvas.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        if (!initialized) {
            setStatus('crie um canvas primeiro');
            return;
        }
        const [x, y] = mouseToGrid(e);
        const tool = TOOLS[currentTool];

        if (tool.mode === 'drag') {
            dragging = true;
            dragStart = { x, y };
            dragLast = { x, y };
            sendDragPreview(x, y);
            setStatus(`arraste — ${currentTool}`, true);
            e.preventDefault();
        } else if (tool.mode === 'single_click') {
            // flood: commit imediato
            const color = hexToRgba(fgInput.value);
            socket.send(tool.action, {
                [tool.paramName]: currentOption,
                x, y, color, preview: false,
            });
            e.preventDefault();
        } else if (tool.mode === 'polygon') {
            polygonVerts.push({ x, y });
            polygonHover = { x, y };
            setStatus(`vértices: ${polygonVerts.length} · direito fecha · Esc cancela`, true);
            sendPolygonPreview(x, y);
            e.preventDefault();
        }
    });

    // ── Mousemove em window para drag/polygon (segue fora do canvas) ──
    window.addEventListener('mousemove', (e) => {
        const [x, y] = mouseToGrid(e);
        coordEl.textContent = `(${x}, ${y})`;

        const tool = TOOLS[currentTool];

        if (tool.mode === 'drag' && dragging) {
            if (dragLast && dragLast.x === x && dragLast.y === y) return;
            if (previewInFlight) {
                pendingDragCoords = { x, y };
            } else {
                sendDragPreview(x, y);
            }
            return;
        }

        if (tool.mode === 'polygon' && polygonVerts.length > 0) {
            if (polygonHover && polygonHover.x === x && polygonHover.y === y) return;
            polygonHover = { x, y };
            if (polygonPreviewInFlight) {
                pendingPolygonHover = { x, y };
            } else {
                sendPolygonPreview(x, y);
            }
        }
    });

    window.addEventListener('mouseup', (e) => {
        if (e.button !== 0) return;
        if (TOOLS[currentTool].mode !== 'drag' || !dragging) return;
        const [x, y] = mouseToGrid(e);
        sendDragCommit(x, y);
        dragging = false;
        dragStart = null;
        dragLast = null;
        pendingDragCoords = null;
        setIdleStatus();
    });

    canvas.addEventListener('mouseleave', () => {
        if (!dragging && polygonVerts.length === 0) coordEl.textContent = '';
    });

    // Clique direito fecha polígono (gesto único, sem competir com Enter)
    canvas.addEventListener('contextmenu', (e) => {
        if (TOOLS[currentTool].mode !== 'polygon') return;
        e.preventDefault();
        if (polygonVerts.length >= 3) {
            commitPolygon();
        } else if (polygonVerts.length > 0) {
            setStatus(`mínimo 3 vértices — atual: ${polygonVerts.length}`);
        }
    });

    // ── Keyboard shortcuts ──
    window.addEventListener('keydown', (e) => {
        const tag = e.target.tagName;
        if (tag === 'INPUT' || tag === 'BUTTON' || tag === 'SELECT' || tag === 'TEXTAREA') return;
        const k = e.key.toLowerCase();
        if (TOOL_KEYS[k]) {
            selectTool(TOOL_KEYS[k]);
            return;
        }
        if (e.key === 'Escape') {
            if (dragging) {
                dragging = false;
                dragStart = null;
                dragLast = null;
                pendingDragCoords = null;
                refreshCanvas();
                setIdleStatus();
            } else if (polygonVerts.length > 0) {
                cancelPolygon();
            }
        }
    });

    // ── Estado inicial ──
    applyAspect();
    rebuildOptions();
    setIdleStatus();
}

main().catch(console.error);
