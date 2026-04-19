export class Renderer {
    constructor(gl, program, texture, quadBuffer) {
        this.gl = gl;
        this.program = program;
        this.texture = texture;
        this.quadBuffer = quadBuffer;
        this.canvas = gl.canvas;
        this.gridSize = 0;
        this.gridUniformLoc = gl.getUniformLocation(program, 'u_grid_size');
    }

    setGridSize(size) {
        this.gridSize = size;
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
            gl.uniform1f(this.gridUniformLoc, this.gridSize);
        }
        this.quadBuffer.bind();
        this.texture.bind(0);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }

    clear() {
        this.gl.clear(this.gl.COLOR_BUFFER_BIT);
    }
}
