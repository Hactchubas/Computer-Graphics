import * as THREE from 'three';
import { buildCourt } from './court_builder.js';
import { PlayerController } from './player.js';
import { CourtSocket, makeUrl } from './network.js';
import { upgradeMaterialTextures } from './texture_loader.js';

// CourtConfig vem do backend (GET /api/court/config) antes de qualquer
// construção de cena. Preenchida pelo bootstrap assíncrono lá embaixo.
let config = null;
const INPUT_INTERVAL_MS = 50;    // 20Hz — só cliente, não é config de gameplay

const colorInput = document.getElementById('colorInput');
const colorLabel = document.getElementById('colorLabel');
const joinForm = document.getElementById('joinForm');
const joinOverlay = document.getElementById('joinOverlay');
const nameInput = document.getElementById('nameInput');
const crosshair = document.getElementById('crosshair');
const forceBar = document.getElementById('forceBar');
const forceFill = document.getElementById('forceFill');
const cestaToast = document.getElementById('cestaToast');
const playerCountEl = document.getElementById('playerCount');
const lightingLabel = document.getElementById('lightingLabel');

colorInput.addEventListener('input', () => {
    colorLabel.textContent = colorInput.value;
});

const canvas = document.getElementById('joinCanvas');
const renderer = new THREE.WebGLRenderer({ canvas, antialias: true });
renderer.setPixelRatio(window.devicePixelRatio);
renderer.setSize(window.innerWidth, window.innerHeight);

const scene = new THREE.Scene();
const camera = new THREE.PerspectiveCamera(70, window.innerWidth / window.innerHeight, 0.1, 200);

window.addEventListener('resize', () => {
    camera.aspect = window.innerWidth / window.innerHeight;
    camera.updateProjectionMatrix();
    renderer.setSize(window.innerWidth, window.innerHeight);
});

// ── Estado da cena ──────────────────────────────────────────────────
let joined = false;
let player = null;
const playerInfo = { name: '', color: '' };

let socket = null;
let myPlayerId = null;
const balls = new Map();         // id → { mesh, heldBy, target Vector3 }
const otherPlayers = new Map();  // id → { group, capsule, label, target, color, name }
let heldBallId = null;           // id da bola que o servidor diz que estou segurando

const LERP_RATE = 18;            // remote bodies (bolas + players)

let mouseDown = false;
let chargeStart = 0;
let lastInputSent = 0;

// ── Toggle de modelo de iluminação ──────────────────────────────────
const LIGHTING_MODES = ['standard', 'phong', 'lambert'];
const LIGHTING_NAMES = { standard: 'Standard', phong: 'Phong', lambert: 'Lambert' };
let lightingMode = 'standard';

function applyLightingModel(mode) {
    const Ctor = mode === 'lambert' ? THREE.MeshLambertMaterial
               : mode === 'phong'   ? THREE.MeshPhongMaterial
               :                       THREE.MeshStandardMaterial;
    scene.traverse((obj) => {
        if (!obj.isMesh) return;
        const m = obj.material;
        if (!m) return;
        // Só troca materiais que já reagem à luz; pula Basic/Sprite.
        if (!(m.isMeshStandardMaterial || m.isMeshPhongMaterial || m.isMeshLambertMaterial)) {
            return;
        }
        const next = new Ctor({
            color: m.color ? m.color.clone() : 0xffffff,
            map: m.map ?? null,
        });
        // Preserva normalMap (funciona em Lambert/Phong/Standard).
        if ('normalMap' in next && m.normalMap) next.normalMap = m.normalMap;
        // roughnessMap + aoMap só valem no Standard.
        if (Ctor === THREE.MeshStandardMaterial) {
            next.roughness = m.roughness ?? 0.7;
            next.metalness = m.metalness ?? 0.1;
            if (m.roughnessMap) next.roughnessMap = m.roughnessMap;
            if (m.aoMap) { next.aoMap = m.aoMap; next.aoMapIntensity = m.aoMapIntensity ?? 1; }
        } else if (Ctor === THREE.MeshPhongMaterial) {
            next.shininess = 40;
        }
        m.dispose();
        obj.material = next;
    });
    lightingLabel.textContent = LIGHTING_NAMES[mode];
}

document.addEventListener('keydown', (e) => {
    if (e.code !== 'KeyT') return;
    const i = LIGHTING_MODES.indexOf(lightingMode);
    lightingMode = LIGHTING_MODES[(i + 1) % LIGHTING_MODES.length];
    applyLightingModel(lightingMode);
});

// ── Audio ───────────────────────────────────────────────────────────
let audioCtx = null;
let toastTimer = null;

function ensureAudio() {
    if (!audioCtx) {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (AC) audioCtx = new AC();
    }
}

function playCestaSound() {
    if (!audioCtx) return;
    const t = audioCtx.currentTime;
    // arpejo ascendente C–E–G–C–E (acorde de C maior + 9ª)
    const freqs = [523.25, 659.25, 783.99, 1046.50, 1318.51];
    freqs.forEach((f, i) => {
        const osc = audioCtx.createOscillator();
        const gain = audioCtx.createGain();
        osc.type = 'triangle';
        osc.frequency.value = f;
        const start = t + i * 0.06;
        gain.gain.setValueAtTime(0, start);
        gain.gain.linearRampToValueAtTime(0.18, start + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.5);
        osc.connect(gain);
        gain.connect(audioCtx.destination);
        osc.start(start);
        osc.stop(start + 0.5);
    });
}

function showCestaToast() {
    cestaToast.classList.add('show');
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
        cestaToast.classList.remove('show');
    }, 900);
}

// ── Materiais e geometrias compartilhadas ───────────────────────────
function makeBasketballTexture() {
    const size = 256;
    const c = document.createElement('canvas');
    c.width = c.height = size;
    const ctx = c.getContext('2d');
    ctx.fillStyle = '#e07c2c';
    ctx.fillRect(0, 0, size, size);
    ctx.strokeStyle = '#1a1a1a';
    ctx.lineWidth = 5;
    // equador horizontal
    ctx.beginPath();
    ctx.moveTo(0, size / 2); ctx.lineTo(size, size / 2);
    ctx.stroke();
    // costura vertical central
    ctx.beginPath();
    ctx.moveTo(size / 2, 0); ctx.lineTo(size / 2, size);
    ctx.stroke();
    // costuras curvas laterais
    ctx.beginPath();
    ctx.arc(0, size / 2, size * 0.35, -Math.PI / 2, Math.PI / 2);
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(size, size / 2, size * 0.35, Math.PI / 2, -Math.PI / 2);
    ctx.stroke();
    const tex = new THREE.CanvasTexture(c);
    tex.colorSpace = THREE.SRGBColorSpace;
    return tex;
}

const ballTexture = makeBasketballTexture();
const ballMaterial = new THREE.MeshStandardMaterial({
    map: ballTexture,
    roughness: 0.55,
    metalness: 0.0,
});

// ── Player avatars (remote) ─────────────────────────────────────────
function roundedRectPath(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y);
    ctx.arcTo(x + w, y, x + w, y + h, r);
    ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r);
    ctx.arcTo(x, y, x + w, y, r);
    ctx.closePath();
}

function makeNameLabel(name, color) {
    const W = 256, H = 64;
    const c = document.createElement('canvas');
    c.width = W; c.height = H;
    const ctx = c.getContext('2d');
    ctx.fillStyle = 'rgba(10, 10, 14, 0.78)';
    roundedRectPath(ctx, 6, 6, W - 12, H - 12, 14);
    ctx.fill();
    ctx.strokeStyle = color;
    ctx.lineWidth = 3;
    roundedRectPath(ctx, 6, 6, W - 12, H - 12, 14);
    ctx.stroke();
    ctx.fillStyle = '#ffffff';
    ctx.font = 'bold 28px "Inter Tight", Inter, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(name.slice(0, 12), W / 2, H / 2 + 2);

    const tex = new THREE.CanvasTexture(c);
    tex.colorSpace = THREE.SRGBColorSpace;
    const mat = new THREE.SpriteMaterial({ map: tex, depthTest: false, transparent: true });
    const sprite = new THREE.Sprite(mat);
    sprite.scale.set(1.0, 0.25, 1);
    return sprite;
}

const PLAYER_RADIUS = 0.3;
const PLAYER_LENGTH = 1.1;
const PLAYER_TOTAL_H = PLAYER_LENGTH + 2 * PLAYER_RADIUS; // ≈ 1.7m

function getOrCreatePlayerMesh(p) {
    if (otherPlayers.has(p.id)) return otherPlayers.get(p.id);

    const group = new THREE.Group();
    const capsuleGeo = new THREE.CapsuleGeometry(PLAYER_RADIUS, PLAYER_LENGTH, 8, 16);
    const capsuleMat = new THREE.MeshLambertMaterial({ color: p.color });
    const capsule = new THREE.Mesh(capsuleGeo, capsuleMat);
    // Centra a cápsula abaixo da posição do olho (pos.y do server).
    capsule.position.y = -PLAYER_TOTAL_H / 2;
    capsule.castShadow = true;
    capsule.receiveShadow = true;
    group.add(capsule);

    const label = makeNameLabel(p.name, p.color);
    label.position.y = 0.4; // acima do topo da cápsula
    group.add(label);

    scene.add(group);

    const entry = {
        group, capsule, label,
        color: p.color, name: p.name,
        target: new THREE.Vector3(p.pos.x, p.pos.y, p.pos.z),
    };
    group.position.copy(entry.target);
    otherPlayers.set(p.id, entry);
    return entry;
}

function removePlayerMesh(id) {
    const entry = otherPlayers.get(id);
    if (!entry) return;
    scene.remove(entry.group);
    entry.capsule.geometry.dispose();
    entry.capsule.material.dispose();
    if (entry.label.material.map) entry.label.material.map.dispose();
    entry.label.material.dispose();
    otherPlayers.delete(id);
}

function getOrCreateBallMesh(b) {
    if (balls.has(b.id)) return balls.get(b.id);
    const geo = new THREE.SphereGeometry(b.radius, 24, 16);
    const mesh = new THREE.Mesh(geo, ballMaterial);
    mesh.castShadow = true;
    mesh.receiveShadow = false;
    mesh.position.set(b.pos.x, b.pos.y, b.pos.z);
    scene.add(mesh);
    const entry = {
        mesh, heldBy: null,
        target: new THREE.Vector3(b.pos.x, b.pos.y, b.pos.z),
    };
    balls.set(b.id, entry);
    return entry;
}

// ── Rede ────────────────────────────────────────────────────────────
function handleServerMsg(msg) {
    switch (msg.type) {
        case 'welcome':
            myPlayerId = msg.player_id;
            console.log('[ws] welcome:', myPlayerId);
            break;

        case 'cesta':
            showCestaToast();
            playCestaSound();
            break;

        case 'state': {
            const seenBalls = new Set();
            for (const b of msg.balls) {
                seenBalls.add(b.id);
                const entry = getOrCreateBallMesh(b);
                entry.heldBy = b.held_by;
                entry.target.set(b.pos.x, b.pos.y, b.pos.z);
            }
            for (const [id, entry] of balls) {
                if (!seenBalls.has(id)) {
                    scene.remove(entry.mesh);
                    balls.delete(id);
                }
            }
            const mine = msg.balls.find((b) => b.held_by === myPlayerId);
            heldBallId = mine ? mine.id : null;

            const seenPlayers = new Set();
            for (const p of msg.players) {
                if (p.id === myPlayerId) continue; // não renderiza o próprio
                seenPlayers.add(p.id);
                const entry = getOrCreatePlayerMesh(p);
                entry.target.set(p.pos.x, p.pos.y, p.pos.z);
            }
            for (const id of [...otherPlayers.keys()]) {
                if (!seenPlayers.has(id)) removePlayerMesh(id);
            }
            // Player counter
            if (playerCountEl) {
                playerCountEl.textContent = `${msg.players.length} online`;
            }
            break;
        }

        default:
            break;
    }
}

function sendInputIfNeeded(now) {
    if (!player || !socket || !myPlayerId) return;
    if (now - lastInputSent < INPUT_INTERVAL_MS) return;
    lastInputSent = now;
    const s = player.getState();
    socket.send({
        type: 'input',
        pos:  { x: s.pos[0],  y: s.pos[1],  z: s.pos[2]  },
        look: { x: s.look[0], y: s.look[1], z: s.look[2] },
    });
}

// ── Pickup / Shoot ──────────────────────────────────────────────────
function nearestUnheldBall() {
    if (!player) return null;
    const s = player.getState();
    let nearestId = null;
    let nearestDist = Infinity;
    for (const [id, entry] of balls) {
        if (entry.heldBy) continue;
        const dx = entry.mesh.position.x - s.pos[0];
        const dy = entry.mesh.position.y - s.pos[1];
        const dz = entry.mesh.position.z - s.pos[2];
        const d = Math.hypot(dx, dy, dz);
        if (d < config.pickup_range && d < nearestDist) {
            nearestId = id;
            nearestDist = d;
        }
    }
    return nearestId;
}

canvas.addEventListener('mousedown', (e) => {
    if (!joined || !player || !player.locked || e.button !== 0) return;

    if (heldBallId === null) {
        // Pickup: click simples na bola próxima
        const id = nearestUnheldBall();
        if (id !== null) {
            socket.send({ type: 'pickup', ball_id: id });
        }
    } else {
        // Já segurando: começa a carregar a força
        mouseDown = true;
        chargeStart = performance.now();
    }
});

canvas.addEventListener('mouseup', (e) => {
    if (e.button !== 0) return;
    if (!mouseDown) return;
    mouseDown = false;

    if (heldBallId !== null && player) {
        const duration = performance.now() - chargeStart;
        const force = Math.min(duration / config.shoot_charge_ms, 1.0);
        if (force < 0.05) return; // toque acidental, ignora
        const s = player.getState();
        socket.send({
            type: 'shoot',
            ball_id: heldBallId,
            dir: { x: s.look[0], y: s.look[1], z: s.look[2] },
            force,
        });
    }
});

// ── Loop ────────────────────────────────────────────────────────────
const fpsEl = document.getElementById('fps');
let frameCount = 0;
let lastFps = performance.now();
let lastFrame = performance.now();
const t0 = performance.now();

function animate() {
    requestAnimationFrame(animate);
    const now = performance.now();
    const dt = Math.min((now - lastFrame) / 1000, 0.1);
    lastFrame = now;

    if (joined && player) {
        player.update(dt);
        crosshair.classList.toggle('active', player.locked);

        // Lerp suave de bolas e outros players em direção ao alvo do servidor.
        const t = Math.min(dt * LERP_RATE, 1.0);
        for (const entry of balls.values()) {
            if (entry.target) entry.mesh.position.lerp(entry.target, t);
        }
        for (const entry of otherPlayers.values()) {
            if (entry.target) entry.group.position.lerp(entry.target, t);
        }

        // Prediction local da bola segurada: mantém ela colada na mão
        // independente do delay do servidor.
        if (heldBallId !== null && balls.has(heldBallId)) {
            const entry = balls.get(heldBallId);
            const s = player.getState();
            entry.mesh.position.set(
                s.pos[0] + s.look[0] * config.hand_forward,
                s.pos[1] + s.look[1] * config.hand_forward - config.hand_drop,
                s.pos[2] + s.look[2] * config.hand_forward,
            );
        }

        // UI da barra de força
        if (mouseDown && heldBallId !== null) {
            const duration = now - chargeStart;
            const force = Math.min(duration / config.shoot_charge_ms, 1.0);
            forceFill.style.width = `${force * 100}%`;
            forceBar.classList.add('active');
        } else {
            forceBar.classList.remove('active');
            forceFill.style.width = '0%';
        }

        sendInputIfNeeded(now);
    } else {
        // Tela de join: câmera orbita.
        const t = (now - t0) / 1000;
        const r = 13;
        camera.position.set(
            Math.sin(t * 0.12) * r,
            3.8,
            Math.cos(t * 0.12) * r,
        );
        camera.lookAt(3.5, 1.5, 0);
    }

    renderer.render(scene, camera);

    frameCount++;
    if (now - lastFps >= 500) {
        const fps = Math.round((frameCount * 1000) / (now - lastFps));
        if (fpsEl) fpsEl.textContent = `${fps} fps`;
        frameCount = 0;
        lastFps = now;
    }
}
// ── Join ────────────────────────────────────────────────────────────
joinForm.addEventListener('submit', (e) => {
    e.preventDefault();
    const name = nameInput.value.trim();
    const color = colorInput.value;
    if (!name) return;
    playerInfo.name = name;
    playerInfo.color = color;
    joinOverlay.classList.add('hidden');

    player = new PlayerController(camera, canvas, { config });
    player.lock();
    joined = true;
    ensureAudio();

    socket = new CourtSocket(makeUrl());
    socket.onOpen = () => {
        console.log('[ws] open');
        socket.send({ type: 'join', name, color });
    };
    socket.onMessage = handleServerMsg;
    socket.onClose = () => console.log('[ws] close');
    socket.connect();
});

// ── Bootstrap ───────────────────────────────────────────────────────
// Puxa a config canônica do backend antes de qualquer construção da cena
// ou início do loop de render. Sem isso, `config` fica null e nada roda.
(async () => {
    try {
        config = await fetch('/api/court/config').then((r) => r.json());
    } catch (err) {
        console.error('[bootstrap] falha ao carregar config, usando defaults:', err);
        // Fallback pra não travar caso o endpoint quebre (matches CourtConfig::DEFAULT).
        config = {
            width: 15.0, length: 10.0, fence_height: 3.5,
            hoop_x: 0.0, hoop_y: 3.05, hoop_z: 4.6,
            rim_radius: 0.225, backboard_offset: 0.35,
            ball_radius: 0.12, pickup_range: 1.8,
            max_shoot_speed: 18.0, shoot_charge_ms: 1500.0,
            hand_forward: 0.55, hand_drop: 0.30, eye_height: 1.7,
        };
    }
    const parts = buildCourt(scene, renderer, config);
    animate();

    // Upgrade progressivo: cada superfície é substituída assim que sua
    // textura chega. A cena já tá renderizando com o fallback procedural.
    if (parts.floor  && config.floor_tex)  upgradeMaterialTextures(parts.floor.material,  config.floor_tex);
    if (parts.grass  && config.grass_tex)  upgradeMaterialTextures(parts.grass.material,  config.grass_tex);
    if (parts.board  && config.board_tex)  upgradeMaterialTextures(parts.board.material,  config.board_tex);
    if (config.ball_tex)                   upgradeMaterialTextures(ballMaterial,          config.ball_tex);
})();
