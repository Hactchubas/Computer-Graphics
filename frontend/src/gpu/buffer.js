/**
 * Fullscreen quad VAO para renderizar textura na tela inteira.
 * Usa TRIANGLE_STRIP com 4 vértices.
 * UV flipped no eixo V (framebuffer row 0 = topo, GL v=0 = base).
 */
export class QuadBuffer {
    constructor(gl, program) {
        this.gl = gl;

        //          x,    y,    u,   v
        const vertices = new Float32Array([
            -1.0, -1.0,  0.0, 1.0,   // bottom-left
             1.0, -1.0,  1.0, 1.0,   // bottom-right
            -1.0,  1.0,  0.0, 0.0,   // top-left
             1.0,  1.0,  1.0, 0.0,   // top-right
        ]);

        this.vao = gl.createVertexArray();
        gl.bindVertexArray(this.vao);

        const vbo = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
        gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);

        const posLoc = gl.getAttribLocation(program, 'a_position');
        gl.enableVertexAttribArray(posLoc);
        gl.vertexAttribPointer(posLoc, 2, gl.FLOAT, false, 16, 0);

        const uvLoc = gl.getAttribLocation(program, 'a_texcoord');
        gl.enableVertexAttribArray(uvLoc);
        gl.vertexAttribPointer(uvLoc, 2, gl.FLOAT, false, 16, 8);

        gl.bindVertexArray(null);
    }

    bind() {
        this.gl.bindVertexArray(this.vao);
    }
}
