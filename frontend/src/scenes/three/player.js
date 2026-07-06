// Controlador de jogador FPS: pointer lock + WASD + mouse look + clamp aos
// limites da quadra. Todas as dimensões vêm da CourtConfig do backend.

const WALK_SPEED = 4.5;          // m/s
const SPRINT_MUL = 1.7;          // Shift segurado
const MOUSE_SENS = 0.0022;       // rad por pixel de movimento
const PITCH_LIMIT = Math.PI / 2 - 0.05;
const MARGIN = 0.35;             // distância mínima da grade

export class PlayerController {
    /**
     * @param {THREE.PerspectiveCamera} camera
     * @param {HTMLElement} domElement   canvas que recebe pointer lock
     * @param {{ config: object, spawn?: [number,number] }} opts
     */
    constructor(camera, domElement, opts = {}) {
        this.camera = camera;
        this.dom = domElement;
        this.locked = false;
        this.config = opts.config;

        const [sx, sz] = opts.spawn ?? [0, -this.config.length / 2 + 1];
        this.position = { x: sx, y: this.config.eye_height, z: sz };
        this.yaw = Math.PI;     // olhando pro +Z (direção do aro)
        this.pitch = 0;

        this.keys = { w: false, a: false, s: false, d: false, shift: false };

        this._onPointerLockChange = this._onPointerLockChange.bind(this);
        this._onMouseMove = this._onMouseMove.bind(this);
        this._onKeyDown = this._onKeyDown.bind(this);
        this._onKeyUp = this._onKeyUp.bind(this);
        this._onCanvasClick = this._onCanvasClick.bind(this);

        document.addEventListener('pointerlockchange', this._onPointerLockChange);
        document.addEventListener('mousemove', this._onMouseMove);
        document.addEventListener('keydown', this._onKeyDown);
        document.addEventListener('keyup', this._onKeyUp);
        this.dom.addEventListener('click', this._onCanvasClick);

        this._syncCamera();
    }

    lock() {
        if (!this.locked) this.dom.requestPointerLock();
    }

    update(dt) {
        if (!this.locked) {
            this._syncCamera();
            return;
        }

        // Direções no plano XZ derivadas do yaw.
        const forwardX = -Math.sin(this.yaw);
        const forwardZ = -Math.cos(this.yaw);
        const rightX   =  Math.cos(this.yaw);
        const rightZ   = -Math.sin(this.yaw);

        let mx = 0, mz = 0;
        if (this.keys.w) { mx += forwardX; mz += forwardZ; }
        if (this.keys.s) { mx -= forwardX; mz -= forwardZ; }
        if (this.keys.d) { mx += rightX;   mz += rightZ;   }
        if (this.keys.a) { mx -= rightX;   mz -= rightZ;   }

        const mlen = Math.hypot(mx, mz);
        if (mlen > 1e-4) {
            mx /= mlen; mz /= mlen;
            const v = WALK_SPEED * (this.keys.shift ? SPRINT_MUL : 1) * dt;
            this.position.x += mx * v;
            this.position.z += mz * v;

            // Clamp aos limites da quadra (dentro das grades).
            const halfW = this.config.width  / 2 - MARGIN;
            const halfL = this.config.length / 2 - MARGIN;
            if (this.position.x >  halfW) this.position.x =  halfW;
            if (this.position.x < -halfW) this.position.x = -halfW;
            if (this.position.z >  halfL) this.position.z =  halfL;
            if (this.position.z < -halfL) this.position.z = -halfL;
        }

        this._syncCamera();
    }

    getState() {
        const cosP = Math.cos(this.pitch);
        return {
            pos: [this.position.x, this.position.y, this.position.z],
            look: [
                -Math.sin(this.yaw) * cosP,
                Math.sin(this.pitch),
                -Math.cos(this.yaw) * cosP,
            ],
        };
    }

    dispose() {
        document.removeEventListener('pointerlockchange', this._onPointerLockChange);
        document.removeEventListener('mousemove', this._onMouseMove);
        document.removeEventListener('keydown', this._onKeyDown);
        document.removeEventListener('keyup', this._onKeyUp);
        this.dom.removeEventListener('click', this._onCanvasClick);
    }

    // ── handlers internos ────────────────────────────────────────────
    _onPointerLockChange() {
        this.locked = document.pointerLockElement === this.dom;
    }

    _onMouseMove(e) {
        if (!this.locked) return;
        this.yaw   -= e.movementX * MOUSE_SENS;
        this.pitch -= e.movementY * MOUSE_SENS;
        if (this.pitch >  PITCH_LIMIT) this.pitch =  PITCH_LIMIT;
        if (this.pitch < -PITCH_LIMIT) this.pitch = -PITCH_LIMIT;
    }

    _onKeyDown(e) {
        switch (e.code) {
            case 'KeyW': this.keys.w = true; break;
            case 'KeyA': this.keys.a = true; break;
            case 'KeyS': this.keys.s = true; break;
            case 'KeyD': this.keys.d = true; break;
            case 'ShiftLeft': case 'ShiftRight': this.keys.shift = true; break;
        }
    }

    _onKeyUp(e) {
        switch (e.code) {
            case 'KeyW': this.keys.w = false; break;
            case 'KeyA': this.keys.a = false; break;
            case 'KeyS': this.keys.s = false; break;
            case 'KeyD': this.keys.d = false; break;
            case 'ShiftLeft': case 'ShiftRight': this.keys.shift = false; break;
        }
    }

    _onCanvasClick() {
        if (!this.locked) this.dom.requestPointerLock();
    }

    _syncCamera() {
        this.camera.position.set(this.position.x, this.position.y, this.position.z);
        const cosP = Math.cos(this.pitch);
        this.camera.lookAt(
            this.position.x - Math.sin(this.yaw) * cosP,
            this.position.y + Math.sin(this.pitch),
            this.position.z - Math.cos(this.yaw) * cosP,
        );
    }
}
