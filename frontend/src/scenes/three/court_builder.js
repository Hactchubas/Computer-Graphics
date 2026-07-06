
import * as THREE from 'three';

export function setupRenderer(renderer) {
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.outputColorSpace = THREE.SRGBColorSpace;
}

/**
 * @param {THREE.Scene} scene
 * @param {THREE.WebGLRenderer} renderer
 * @param {object} config  vinda de /api/court/config
 */
/**
 * @returns {{ floor: THREE.Mesh, grass: THREE.Mesh, board: THREE.Mesh }}
 * Meshes cujos materiais precisam ser upgradeados assincronamente com texturas.
 */
export function buildCourt(scene, renderer, config) {
    setupRenderer(renderer);
    addSky(scene);
    addLights(scene, config);
    const { floor, grass } = addFloor(scene, config);
    addFences(scene, config);
    const { board } = addHoop(scene, config);
    return { floor, grass, board };
}

// ── Céu ──────────────────────────────────────────────────────────────
function addSky(scene) {
    scene.background = new THREE.Color(0x88b3d6);
    scene.fog = new THREE.Fog(0x88b3d6, 30, 80);
}

// ── Luzes ────────────────────────────────────────────────────────────
function addLights(scene, config) {
    const ambient = new THREE.AmbientLight(0xffffff, 0.35);
    scene.add(ambient);

    const hemi = new THREE.HemisphereLight(0xaad6ff, 0x665544, 0.45);
    hemi.position.set(0, 50, 0);
    scene.add(hemi);

    const sun = new THREE.DirectionalLight(0xfff2d9, 1.0);
    sun.position.set(8, 14, 6);
    sun.castShadow = true;
    sun.shadow.mapSize.set(2048, 2048);
    sun.shadow.camera.near = 0.5;
    sun.shadow.camera.far = 60;
    // Shadow frustum dimensionado pra cobrir a quadra + margem.
    const shadowSize = Math.max(config.width, config.length);
    sun.shadow.camera.left = -shadowSize;
    sun.shadow.camera.right = shadowSize;
    sun.shadow.camera.top = shadowSize;
    sun.shadow.camera.bottom = -shadowSize;
    sun.shadow.bias = -0.0005;
    scene.add(sun);
}

// ── Chão ─────────────────────────────────────────────────────────────
function makeCourtTexture() {
    const size = 1024;
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = size;
    const ctx = canvas.getContext('2d');

    ctx.fillStyle = '#c79068';
    ctx.fillRect(0, 0, size, size);

    ctx.fillStyle = 'rgba(0, 0, 0, 0.05)';
    for (let y = 0; y < size; y += 64) {
        ctx.fillRect(0, y, size, 32);
    }
    ctx.strokeStyle = 'rgba(0, 0, 0, 0.10)';
    ctx.lineWidth = 1;
    for (let y = 0; y < size; y += 32) {
        ctx.beginPath();
        ctx.moveTo(0, y); ctx.lineTo(size, y);
        ctx.stroke();
    }

    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 5;
    ctx.strokeRect(20, 20, size - 40, size - 40);

    // aro no lado +Z (parte de baixo da textura)
    const keyW = 360, keyH = 220;
    const keyX = (size - keyW) / 2;
    const keyY = size - 20 - keyH;
    ctx.strokeRect(keyX, keyY, keyW, keyH);

    ctx.beginPath();
    ctx.arc(size / 2, keyY, 110, 0, 2 * Math.PI);
    ctx.stroke();

    ctx.beginPath();
    ctx.arc(size / 2, size - 80, 380, Math.PI, 0, true);
    ctx.stroke();

    ctx.beginPath();
    ctx.moveTo(size / 2 - 380, size - 80);
    ctx.lineTo(size / 2 - 380, size - 20);
    ctx.moveTo(size / 2 + 380, size - 80);
    ctx.lineTo(size / 2 + 380, size - 20);
    ctx.stroke();

    const tex = new THREE.CanvasTexture(canvas);
    tex.colorSpace = THREE.SRGBColorSpace;
    return tex;
}

function addFloor(scene, config) {
    const tex = makeCourtTexture();
    const geo = new THREE.PlaneGeometry(config.width, config.length);
    // Attribute uv2 requerido pra aoMap funcionar quando o upgrade chegar.
    geo.setAttribute('uv2', geo.getAttribute('uv'));
    const mat = new THREE.MeshStandardMaterial({
        map: tex,
        roughness: 0.85,
        metalness: 0.05,
    });
    const floor = new THREE.Mesh(geo, mat);
    floor.rotation.x = -Math.PI / 2;
    floor.receiveShadow = true;
    scene.add(floor);

    const grassGeo = new THREE.PlaneGeometry(120, 120);
    grassGeo.setAttribute('uv2', grassGeo.getAttribute('uv'));
    const grassMat = new THREE.MeshStandardMaterial({
        color: 0x4a7c3a,
        roughness: 1.0,
    });
    const grass = new THREE.Mesh(grassGeo, grassMat);
    grass.rotation.x = -Math.PI / 2;
    grass.position.y = -0.01;
    grass.receiveShadow = true;
    scene.add(grass);

    return { floor, grass };
}

// ── Grades ───────────────────────────────────────────────────────────
function makeFenceTexture() {
    const size = 128;
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = size;
    const ctx = canvas.getContext('2d');
    ctx.clearRect(0, 0, size, size);
    ctx.strokeStyle = '#dddddd';
    ctx.lineWidth = 1.5;

    const cell = 24;
    ctx.beginPath();
    for (let i = -size; i < size * 2; i += cell) {
        ctx.moveTo(i, 0); ctx.lineTo(i + size, size);
        ctx.moveTo(i, size); ctx.lineTo(i + size, 0);
    }
    ctx.stroke();

    const tex = new THREE.CanvasTexture(canvas);
    tex.wrapS = tex.wrapT = THREE.RepeatWrapping;
    return tex;
}

function addFences(scene, config) {
    const tex = makeFenceTexture();
    const mat = new THREE.MeshBasicMaterial({
        map: tex,
        transparent: true,
        side: THREE.DoubleSide,
        depthWrite: false,
    });

    const W = config.width;
    const L = config.length;
    const H = config.fence_height;

    function addFence(w, posX, posZ, rotY) {
        const t = tex.clone();
        t.wrapS = t.wrapT = THREE.RepeatWrapping;
        t.repeat.set(w / 2, H / 2);
        t.needsUpdate = true;
        const m = mat.clone();
        m.map = t;
        const geo = new THREE.PlaneGeometry(w, H);
        const mesh = new THREE.Mesh(geo, m);
        mesh.position.set(posX, H / 2, posZ);
        mesh.rotation.y = rotY;
        scene.add(mesh);

        const postGeo = new THREE.CylinderGeometry(0.04, 0.04, H + 0.2, 8);
        const postMat = new THREE.MeshStandardMaterial({ color: 0x666666, roughness: 0.6 });
        const cosY = Math.cos(rotY), sinY = Math.sin(rotY);
        for (const sign of [-1, 1]) {
            const px = posX + cosY * (w / 2) * sign;
            const pz = posZ - sinY * (w / 2) * sign;
            const post = new THREE.Mesh(postGeo, postMat);
            post.position.set(px, H / 2, pz);
            post.castShadow = true;
            scene.add(post);
        }
    }

    addFence(W, 0,  L / 2, 0);
    addFence(W, 0, -L / 2, Math.PI);
    addFence(L, W / 2, 0, -Math.PI / 2);
    addFence(L, -W / 2, 0, Math.PI / 2);
}

// ── Aro + tabela + rede ──────────────────────────────────────────────
function addHoop(scene, config) {
    const group = new THREE.Group();
    const {
        hoop_x: hx, hoop_y: hy, hoop_z: hz,
        rim_radius: rr, backboard_offset: bo,
        board_width: bw, board_height: bh, board_thickness: bt,
        board_y_offset: byo,
    } = config;

    const boardGeo = new THREE.BoxGeometry(bw, bh, bt);
    boardGeo.setAttribute('uv2', boardGeo.getAttribute('uv'));
    const boardMat = new THREE.MeshStandardMaterial({
        color: 0xffffff,
        roughness: 0.4,
    });
    const board = new THREE.Mesh(boardGeo, boardMat);
    board.position.set(hx, hy + byo, hz + bo);
    board.castShadow = true;
    board.receiveShadow = true;
    group.add(board);

    const targetGeo = new THREE.PlaneGeometry(0.6, 0.45);
    const targetMat = new THREE.MeshBasicMaterial({
        color: 0xff5533,
        side: THREE.DoubleSide,
    });
    const target = new THREE.Mesh(targetGeo, targetMat);
    target.position.set(hx, hy + byo - 0.15, hz + bo - bt / 2 - 0.001);
    group.add(target);

    const rimGeo = new THREE.TorusGeometry(rr, 0.018, 8, 32);
    const rimMat = new THREE.MeshStandardMaterial({
        color: 0xff6622,
        roughness: 0.35,
        metalness: 0.6,
    });
    const rim = new THREE.Mesh(rimGeo, rimMat);
    rim.position.set(hx, hy, hz);
    rim.rotation.x = Math.PI / 2;
    rim.castShadow = true;
    group.add(rim);

    const netGeo = new THREE.CylinderGeometry(rr * 0.95, rr * 0.5, 0.35, 16, 1, true);
    const netCanvas = document.createElement('canvas');
    netCanvas.width = netCanvas.height = 64;
    const nctx = netCanvas.getContext('2d');
    nctx.clearRect(0, 0, 64, 64);
    nctx.strokeStyle = 'rgba(255,255,255,0.9)';
    nctx.lineWidth = 1;
    for (let i = 0; i < 64; i += 8) {
        nctx.beginPath();
        nctx.moveTo(i, 0); nctx.lineTo(i + 32, 64);
        nctx.moveTo(i, 64); nctx.lineTo(i + 32, 0);
        nctx.stroke();
    }
    const netTex = new THREE.CanvasTexture(netCanvas);
    netTex.wrapS = netTex.wrapT = THREE.RepeatWrapping;
    netTex.repeat.set(3, 1);
    const netMat = new THREE.MeshBasicMaterial({
        map: netTex,
        transparent: true,
        opacity: 0.85,
        side: THREE.DoubleSide,
        depthWrite: false,
    });
    const net = new THREE.Mesh(netGeo, netMat);
    net.position.set(hx, hy - 0.175, hz);
    group.add(net);

    const poleGeo = new THREE.CylinderGeometry(0.08, 0.08, hy + 0.6, 8);
    const poleMat = new THREE.MeshStandardMaterial({ color: 0x444444, roughness: 0.6 });
    const pole = new THREE.Mesh(poleGeo, poleMat);
    pole.position.set(hx, (hy + 0.6) / 2, hz + bo + 0.3);
    pole.castShadow = true;
    group.add(pole);

    scene.add(group);
    return { board };
}
