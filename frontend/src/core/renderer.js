export class Renderer {
    constructor(gl, program, texture, quadBuffer) {
        this.gl = gl;
        this.program = program;
        this.texture = texture;
        this.quadBuffer = quadBuffer;
        this.canvas = gl.canvas;
        this.gridW = 0;
        this.gridH = 0;
        this.gridUniformLoc = gl.getUniformLocation(program, 'u_grid_size');
    }

    /**
     * Define o tamanho lógico do grid para o overlay de linhas no shader.
     * Aceita 1 arg (quadrado) ou 2 args (W x H).
     */
    setGridSize(w, h = null) {
        this.gridW = w;
        this.gridH = h === null ? w : h;
    }

    render(frame) {
        switch (frame.mode) {
            case 'points':
                this.renderPoints(frame.data);
                break;
            case 'image':
                this.renderImage(frame);
                break;
            case 'params':
                break;
        }
    }

    renderPoints(data) {
        const w = this.canvas.width;
        const h = this.canvas.height;
        const pixels = new Uint8Array(w * h * 4);

        const [r, g, b, a] = data.color || [255, 255, 255, 255];
        for (const [x, y] of data.points) {
            if (x >= 0 && x < w && y >= 0 && y < h) {
                const idx = (y * w + x) * 4;
                pixels[idx] = r;
                pixels[idx + 1] = g;
                pixels[idx + 2] = b;
                pixels[idx + 3] = a;
            }
        }

        this.texture.update(pixels, w, h);
        this.drawQuad();
    }

    renderImage(frame) {
        const bytes = Uint8Array.from(atob(frame.data), c => c.charCodeAt(0));
        this.texture.update(bytes, frame.width, frame.height);
        this.drawQuad();
    }

    drawQuad() {
        const gl = this.gl;
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.useProgram(this.program);
        if (this.gridUniformLoc !== null) {
            gl.uniform2f(this.gridUniformLoc, this.gridW, this.gridH);
        }
        this.quadBuffer.bind();
        this.texture.bind(0);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }

    clear() {
        this.gl.clear(this.gl.COLOR_BUFFER_BIT);
    }
}
