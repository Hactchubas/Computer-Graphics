import { initGL } from '../core/gl.js';
import { Socket } from '../core/socket.js';
import { Renderer } from '../core/renderer.js';
import { createProgram, loadShader } from '../gpu/shader.js';
import { Texture } from '../gpu/texture.js';
import { QuadBuffer } from '../gpu/buffer.js';

const IMG_SIZE = 150;

async function main() {
    const { gl, canvas } = initGL('canvas');

    const vertSrc = await loadShader('/shaders/quad.vert');
    const fragSrc = await loadShader('/shaders/texture.frag');
    const program = createProgram(gl, vertSrc, fragSrc);

    const texture = new Texture(gl);
    texture.setFilter(gl.LINEAR);
    const quadBuffer = new QuadBuffer(gl, program);
    const renderer = new Renderer(gl, program, texture, quadBuffer);

    const dot = document.getElementById('status');
    const fpsEl = document.getElementById('fps');
    const iterEl = document.getElementById('iter');
    const playBtn = document.getElementById('play');
    const stepBtn = document.getElementById('step');
    const resetBtn = document.getElementById('reset');
    const chipsEl = document.getElementById('pipeline-chips');

    let frameCount = 0;
    let lastTime = performance.now();
    let playing = false;
    let iteration = 0;
    let expectingInit = true;
    let pipeline = ['ycbcr', 'hsv'];

    function renderChips() {
        chipsEl.innerHTML = '';
        pipeline.forEach((space, i) => {
            const chip = document.createElement('span');
            chip.className = 'chip';
            chip.textContent = space.toUpperCase();
            chip.title = 'Clique para remover';
            chip.addEventListener('click', () => {
                pipeline.splice(i, 1);
                renderChips();
            });
            chipsEl.appendChild(chip);

            if (i < pipeline.length - 1) {
                const arrow = document.createElement('span');
                arrow.className = 'pipeline-arrow';
                arrow.textContent = '→';
                chipsEl.appendChild(arrow);
            }
        });
    }

    renderChips();

    // Botões de adicionar espaço
    document.querySelectorAll('.pipeline-add button').forEach(btn => {
        btn.addEventListener('click', () => {
            pipeline.push(btn.dataset.space);
            renderChips();
        });
    });

    const socket = new Socket(`ws://${location.host}/ws`, (frame) => {
        renderer.render(frame);
        frameCount++;

        if (expectingInit) {
            expectingInit = false;
        } else {
            iteration++;
            iterEl.textContent = `Iteracao ${iteration}`;
        }

        if (playing) {
            socket.send('color_step', { pipeline });
        }
    });

    const waitConn = setInterval(() => {
        if (socket.ws && socket.ws.readyState === WebSocket.OPEN) {
            clearInterval(waitConn);
            socket.send('color_init', { width: IMG_SIZE, height: IMG_SIZE });
        }
    }, 50);

    setInterval(() => {
        const on = socket.ws && socket.ws.readyState === WebSocket.OPEN;
        dot.className = on ? 'status-dot connected' : 'status-dot';

        const now = performance.now();
        const elapsed = (now - lastTime) / 1000;
        if (frameCount > 0) {
            fpsEl.textContent = `${Math.round(frameCount / elapsed)} fps`;
        }
        frameCount = 0;
        lastTime = now;
    }, 500);

    playBtn.addEventListener('click', () => {
        playing = !playing;
        playBtn.textContent = playing ? 'Pause' : 'Play';
        if (playing) {
            socket.send('color_step', { pipeline });
        }
    });

    stepBtn.addEventListener('click', () => {
        playing = false;
        playBtn.textContent = 'Play';
        socket.send('color_step', { pipeline });
    });

    resetBtn.addEventListener('click', () => {
        playing = false;
        playBtn.textContent = 'Play';
        iteration = 0;
        iterEl.textContent = `Iteracao ${iteration}`;
        expectingInit = true;
        socket.send('color_init', { width: IMG_SIZE, height: IMG_SIZE });
    });
}

main().catch(console.error);
