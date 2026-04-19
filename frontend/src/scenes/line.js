import { initGL } from '../core/gl.js';
import { Socket } from '../core/socket.js';
import { Renderer } from '../core/renderer.js';
import { createProgram, loadShader } from '../gpu/shader.js';
import { Texture } from '../gpu/texture.js';
import { QuadBuffer } from '../gpu/buffer.js';

const GRID_SIZE = 100;


async function main() {
    const { gl, canvas } = initGL('canvas');

    const vertSrc = await loadShader('/shaders/quad.vert');
    const fragSrc = await loadShader('/shaders/texture.frag');
    const program = createProgram(gl, vertSrc, fragSrc);

    const texture = new Texture(gl);
    const quadBuffer = new QuadBuffer(gl, program);
    const renderer = new Renderer(gl, program, texture, quadBuffer);
    renderer.setGridSize(GRID_SIZE);

    const dot = document.getElementById('status');
    const fpsEl = document.getElementById('fps');
    let frameCount = 0;
    let lastTime = performance.now();

    let awaiting = false;

    const socket = new Socket(`ws://${location.host}/ws`, (frame) => {
        renderer.render(frame);
        frameCount++;
        awaiting = false;
    });

    setInterval(() => {
        const on = socket.ws && socket.ws.readyState === WebSocket.OPEN;
        dot.className = on ? 'status-dot connected' : 'status-dot';

        const now = performance.now();
        const elapsed = (now - lastTime) / 1000;
        fpsEl.textContent = `${Math.round(frameCount / elapsed)} fps`;
        frameCount = 0;
        lastTime = now;
    }, 500);

    let lastGx = -1, lastGy = -1;
    let dirty = false;

    const input = document.getElementById("sizeInput");
    let grid_size = input ? Number(input.value) : GRID_SIZE;
    input.addEventListener("input", () => {
      grid_size = Number(input.value);
    });

    canvas.addEventListener('mousemove', (e) => {
        renderer.setGridSize(grid_size);
        
        const rect = canvas.getBoundingClientRect();
        const gx = Math.floor(((e.clientX - rect.left) / rect.width) * grid_size);
        const gy = Math.floor(((e.clientY - rect.top) / rect.height) * grid_size);

        if (gx >= 0 && gx < grid_size && gy >= 0 && gy < grid_size
            && (gx !== lastGx || gy !== lastGy)) {
            lastGx = gx;
            lastGy = gy;
            dirty = true;
        }
    });

    function tick() {
        if (dirty && !awaiting) {
            dirty = false;
            awaiting = true;
            socket.send('draw_line', {
                x0: 0, y0: 0,
                x1: lastGx, y1: lastGy,
                grid_w: grid_size, grid_h: grid_size,
            });
        }
        requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
}

main().catch(console.error);
