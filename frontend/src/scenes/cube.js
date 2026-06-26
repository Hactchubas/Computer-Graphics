import { initGL } from '../core/gl.js';
import { loadShader, createProgram } from '../gpu/shader.js';
import { Mesh } from '../gpu/mesh.js';

const { mat4 } = window.glMatrix;

function interleave(positions, colors) {
    const n = positions.length;
    const out = new Float32Array(n * 6);
    for (let i = 0; i < n; i++) {
        out[i * 6 + 0] = positions[i][0];
        out[i * 6 + 1] = positions[i][1];
        out[i * 6 + 2] = positions[i][2];
        out[i * 6 + 3] = colors[i][0];
        out[i * 6 + 4] = colors[i][1];
        out[i * 6 + 5] = colors[i][2];
    }
    return out;
}

async function main() {
    const { gl, canvas } = initGL('canvas');

    const [meshData, vertSrc, fragSrc] = await Promise.all([
        fetch('/api/mesh/cube').then(r => r.json()),
        loadShader('/shaders/cube.vert'),
        loadShader('/shaders/cube.frag'),
    ]);

    const program = createProgram(gl, vertSrc, fragSrc);

    const mesh = new Mesh(gl, program, {
        vertices:   interleave(meshData.positions, meshData.colors),
        indices:    new Uint16Array(meshData.indices),
        stride:     24,
        attributes: [
            { name: 'a_position', size: 3, offset: 0  },
            { name: 'a_color',    size: 3, offset: 12 },
        ],
    });

    // Gizmo: 3 segmentos de linha do origem em +X (verm), +Y (verde), +Z (azul).
    const axesMesh = new Mesh(gl, program, {
        vertices: new Float32Array([
            // pos x,y,z      cor r,g,b
            0, 0, 0,          1.00, 0.30, 0.30,  // X start
            1, 0, 0,          1.00, 0.30, 0.30,  // X end
            0, 0, 0,          0.30, 1.00, 0.30,  // Y start
            0, 1, 0,          0.30, 1.00, 0.30,  // Y end
            0, 0, 0,          0.30, 0.50, 1.00,  // Z start
            0, 0, 1,          0.30, 0.50, 1.00,  // Z end
        ]),
        indices: new Uint16Array([0, 1, 2, 3, 4, 5]),
        stride: 24,
        attributes: [
            { name: 'a_position', size: 3, offset: 0  },
            { name: 'a_color',    size: 3, offset: 12 },
        ],
        primitive: gl.LINES,
    });

    const bgRGB = [0.03, 0.03, 0.05];
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(bgRGB[0], bgRGB[1], bgRGB[2], 1.0);
    gl.enable(gl.DEPTH_TEST);
    gl.enable(gl.CULL_FACE);

    const uModel = gl.getUniformLocation(program, 'u_modelMatrix');
    const uView  = gl.getUniformLocation(program, 'u_viewMatrix');
    const uProj  = gl.getUniformLocation(program, 'u_projectionMatrix');

    const cubeRot = mat4.create();
    const view = mat4.create();
    const projection = mat4.create();

    let projectionMode = 'perspective';
    let fovRad = Math.PI / 4;

    function computeProjection(out) {
        const aspect = canvas.width / canvas.height;
        if (projectionMode === 'perspective') {
            mat4.perspective(out, fovRad, aspect, 0.1, 100);
        } else {
            // Mantém o framing semelhante ao da perspectiva no plano focal:
            // half_height = distance * tan(fov / 2).
            const halfH = camera.distance * Math.tan(fovRad / 2);
            const halfW = halfH * aspect;
            mat4.ortho(out, -halfW, halfW, -halfH, halfH, 0.1, 100);
        }
    }

    let zoomMin = 1.5;
    const ZOOM_MAX = 20;
    let cubeScale = 1.0;
    let autoRotate = false;
    let autoRotateSpeed = 1.0; // rad/s
    const model = mat4.create();

    const CAM_DEFAULT = { azimuth: 0.6, elevation: 0.4, distance: 5.0 };
    const camera = {
        azimuth: CAM_DEFAULT.azimuth,
        elevation: CAM_DEFAULT.elevation,
        distance: CAM_DEFAULT.distance,
        target: [0, 0, 0],
    };

    function computeView(out) {
        const cosE = Math.cos(camera.elevation);
        const eye = [
            camera.target[0] + camera.distance * cosE * Math.sin(camera.azimuth),
            camera.target[1] + camera.distance * Math.sin(camera.elevation),
            camera.target[2] + camera.distance * cosE * Math.cos(camera.azimuth),
        ];
        mat4.lookAt(out, eye, camera.target, [0, 1, 0]);
    }

    let dragMode = null; // 'cube' | 'camera' | null — travado no mousedown
    let lastMouseX = 0;
    let lastMouseY = 0;
    const SENS_CUBE = 0.01;
    const SENS_CAM = 0.005;
    const ELEV_LIMIT = Math.PI / 2 - 0.05;
    const rotDelta = mat4.create();

    canvas.addEventListener('mousedown', (e) => {
        dragMode = e.shiftKey ? 'cube' : 'camera';
        lastMouseX = e.clientX;
        lastMouseY = e.clientY;
    });

    canvas.addEventListener('mousemove', (e) => {
        if (!dragMode) return;
        const dx = e.clientX - lastMouseX;
        const dy = e.clientY - lastMouseY;
        lastMouseX = e.clientX;
        lastMouseY = e.clientY;

        if (dragMode === 'cube') {
            mat4.identity(rotDelta);
            mat4.rotateY(rotDelta, rotDelta, dx * SENS_CUBE);
            mat4.rotateX(rotDelta, rotDelta, dy * SENS_CUBE);
            mat4.multiply(cubeRot, rotDelta, cubeRot);
        } else if (dragMode === 'camera') {
            camera.azimuth   -= dx * SENS_CAM;
            camera.elevation += dy * SENS_CAM;
            if (camera.elevation >  ELEV_LIMIT) camera.elevation =  ELEV_LIMIT;
            if (camera.elevation < -ELEV_LIMIT) camera.elevation = -ELEV_LIMIT;
        }
    });

    const releaseDrag = () => { dragMode = null; };
    canvas.addEventListener('mouseup', releaseDrag);
    canvas.addEventListener('mouseleave', releaseDrag);

    canvas.addEventListener('wheel', (e) => {
        e.preventDefault();
        const ZOOM_SENS = 0.0015;
        camera.distance *= Math.exp(e.deltaY * ZOOM_SENS);
        if (camera.distance < zoomMin) camera.distance = zoomMin;
        if (camera.distance > ZOOM_MAX) camera.distance = ZOOM_MAX;
    }, { passive: false });

    const resetBtn = document.getElementById('resetCamBtn');
    if (resetBtn) {
        resetBtn.addEventListener('click', () => {
            camera.azimuth = CAM_DEFAULT.azimuth;
            camera.elevation = CAM_DEFAULT.elevation;
            camera.distance = CAM_DEFAULT.distance;
            resetBtn.blur();
        });
    }

    function wireRadios(containerId, onChange) {
        const container = document.getElementById(containerId);
        if (!container) return;
        container.addEventListener('change', (e) => {
            const target = e.target;
            if (!(target instanceof HTMLInputElement) || target.type !== 'radio') return;
            container.querySelectorAll('label').forEach(l => l.classList.remove('checked'));
            target.parentElement.classList.add('checked');
            onChange(target.value);
        });
    }

    wireRadios('projectionRadios', (v) => { projectionMode = v; });
    wireRadios('depthRadios', (v) => {
        if (v === 'on') gl.enable(gl.DEPTH_TEST);
        else gl.disable(gl.DEPTH_TEST);
    });
    wireRadios('cullRadios', (v) => {
        if (v === 'off') {
            gl.disable(gl.CULL_FACE);
        } else {
            gl.enable(gl.CULL_FACE);
            gl.cullFace(v === 'back' ? gl.BACK : gl.FRONT);
        }
    });

    // Sliders e botões adicionais.
    const fovSlider = document.getElementById('fovSlider');
    const fovValue  = document.getElementById('fovValue');
    fovSlider?.addEventListener('input', () => {
        const deg = parseFloat(fovSlider.value);
        fovRad = deg * Math.PI / 180;
        if (fovValue) fovValue.textContent = `${deg.toFixed(0)}°`;
    });

    const zoomMinSlider = document.getElementById('zoomMinSlider');
    const zoomMinValue  = document.getElementById('zoomMinValue');
    zoomMinSlider?.addEventListener('input', () => {
        zoomMin = parseFloat(zoomMinSlider.value);
        if (zoomMinValue) zoomMinValue.textContent = zoomMin.toFixed(1);
        if (camera.distance < zoomMin) camera.distance = zoomMin;
    });

    const scaleSlider = document.getElementById('scaleSlider');
    const scaleValue  = document.getElementById('scaleValue');
    scaleSlider?.addEventListener('input', () => {
        cubeScale = parseFloat(scaleSlider.value);
        if (scaleValue) scaleValue.textContent = `${cubeScale.toFixed(1)}×`;
    });

    const autoRotateBtn = document.getElementById('autoRotateBtn');
    autoRotateBtn?.addEventListener('click', () => {
        autoRotate = !autoRotate;
        autoRotateBtn.textContent = `Auto-girar: ${autoRotate ? 'on' : 'off'}`;
        autoRotateBtn.classList.toggle('active', autoRotate);
        autoRotateBtn.blur();
    });

    const speedSlider = document.getElementById('speedSlider');
    const speedValue  = document.getElementById('speedValue');
    speedSlider?.addEventListener('input', () => {
        autoRotateSpeed = parseFloat(speedSlider.value);
        if (speedValue) speedValue.textContent = `${autoRotateSpeed.toFixed(1)}×`;
    });

    const bgColor = document.getElementById('bgColor');
    const bgLabel = document.getElementById('bgLabel');
    bgColor?.addEventListener('input', () => {
        const hex = bgColor.value;
        const r = parseInt(hex.slice(1, 3), 16) / 255;
        const g = parseInt(hex.slice(3, 5), 16) / 255;
        const b = parseInt(hex.slice(5, 7), 16) / 255;
        bgRGB[0] = r; bgRGB[1] = g; bgRGB[2] = b;
        gl.clearColor(r, g, b, 1.0);
        if (bgLabel) bgLabel.textContent =
            `rgb(${Math.round(r*255)}, ${Math.round(g*255)}, ${Math.round(b*255)})`;
    });

    // Gizmo de eixos: sub-viewport no canto inferior esquerdo, mostra a
    // orientação dos eixos do mundo conforme a câmera orbita.
    const GIZMO_SIZE = 110;
    const GIZMO_PAD = 14;
    const GIZMO_BG = [0.10, 0.10, 0.14];
    const gizmoModel = mat4.create();
    const gizmoView = mat4.create();
    const gizmoProj = mat4.create();

    function drawGizmo() {
        gl.viewport(GIZMO_PAD, GIZMO_PAD, GIZMO_SIZE, GIZMO_SIZE);
        gl.scissor(GIZMO_PAD, GIZMO_PAD, GIZMO_SIZE, GIZMO_SIZE);
        gl.enable(gl.SCISSOR_TEST);
        gl.clearColor(GIZMO_BG[0], GIZMO_BG[1], GIZMO_BG[2], 1.0);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

        // Mesma orientação da câmera principal, mas distância fixa e alvo na origem.
        const cosE = Math.cos(camera.elevation);
        const D = 3;
        const eye = [
            D * cosE * Math.sin(camera.azimuth),
            D * Math.sin(camera.elevation),
            D * cosE * Math.cos(camera.azimuth),
        ];
        mat4.lookAt(gizmoView, eye, [0, 0, 0], [0, 1, 0]);
        mat4.ortho(gizmoProj, -1.4, 1.4, -1.4, 1.4, 0.1, 100);
        mat4.identity(gizmoModel);

        gl.uniformMatrix4fv(uModel, false, gizmoModel);
        gl.uniformMatrix4fv(uView,  false, gizmoView);
        gl.uniformMatrix4fv(uProj,  false, gizmoProj);
        axesMesh.draw();

        // Restaura viewport principal e clearColor pro próximo frame.
        gl.disable(gl.SCISSOR_TEST);
        gl.viewport(0, 0, canvas.width, canvas.height);
        gl.clearColor(bgRGB[0], bgRGB[1], bgRGB[2], 1.0);
    }

    const fpsEl = document.getElementById('fps');
    let frameCount = 0;
    let lastFpsUpdate = performance.now();
    let lastFrameTime = performance.now();

    function frame() {
        const now = performance.now();
        const dt = (now - lastFrameTime) / 1000;
        lastFrameTime = now;

        if (autoRotate) {
            mat4.rotateY(cubeRot, cubeRot, autoRotateSpeed * dt);
        }

        // model = cubeRot * scale (escala uniforme)
        mat4.copy(model, cubeRot);
        mat4.scale(model, model, [cubeScale, cubeScale, cubeScale]);

        computeView(view);
        computeProjection(projection);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
        gl.useProgram(program);
        gl.uniformMatrix4fv(uModel, false, model);
        gl.uniformMatrix4fv(uView,  false, view);
        gl.uniformMatrix4fv(uProj,  false, projection);
        mesh.draw();

        drawGizmo();

        frameCount++;
        if (now - lastFpsUpdate >= 500) {
            const fps = Math.round((frameCount * 1000) / (now - lastFpsUpdate));
            if (fpsEl) fpsEl.textContent = `${fps} fps`;
            frameCount = 0;
            lastFpsUpdate = now;
        }
        requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
}

main().catch(err => console.error('[cube]', err));
