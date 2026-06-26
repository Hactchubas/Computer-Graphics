/**
 * Mesh indexada: VAO + VBO interleaved + IBO. Genérica para qualquer conjunto
 * de atributos (posição, cor, normal, UV, ...) — recebe o descritor e amarra
 * `vertexAttribPointer` para cada um.
 *
 * @example
 *   const mesh = new Mesh(gl, program, {
 *     vertices: new Float32Array([...]),  // interleaved
 *     indices:  new Uint16Array([...]),
 *     stride:   24,                       // bytes por vértice
 *     attributes: [
 *       { name: 'a_position', size: 3, offset: 0  },
 *       { name: 'a_color',    size: 3, offset: 12 },
 *     ],
 *   });
 *   mesh.draw();
 */
export class Mesh {
    /**
     * @param {WebGL2RenderingContext} gl
     * @param {WebGLProgram} program
     * @param {{
     *   vertices: Float32Array,
     *   indices:  Uint16Array,
     *   stride:   number,
     *   attributes: { name: string, size: number, offset: number }[],
     *   primitive?: number,  // gl.TRIANGLES (default) | gl.LINES | gl.POINTS
     * }} desc
     */
    constructor(gl, program, desc) {
        this.gl = gl;
        this.indexCount = desc.indices.length;
        this.primitive = desc.primitive ?? gl.TRIANGLES;

        this.vao = gl.createVertexArray();
        gl.bindVertexArray(this.vao);

        this.vbo = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, this.vbo);
        gl.bufferData(gl.ARRAY_BUFFER, desc.vertices, gl.STATIC_DRAW);

        for (const attr of desc.attributes) {
            const loc = gl.getAttribLocation(program, attr.name);
            if (loc < 0) {
                console.warn(`Mesh: atributo "${attr.name}" não encontrado no program (ignorado).`);
                continue;
            }
            gl.enableVertexAttribArray(loc);
            gl.vertexAttribPointer(loc, attr.size, gl.FLOAT, false, desc.stride, attr.offset);
        }

        this.ibo = gl.createBuffer();
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.ibo);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, desc.indices, gl.STATIC_DRAW);

        gl.bindVertexArray(null);
        gl.bindBuffer(gl.ARRAY_BUFFER, null);
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, null);
    }

    /** Encaixa o VAO e dispara `gl.drawElements(primitive, n, UNSIGNED_SHORT, 0)`. */
    draw() {
        const gl = this.gl;
        gl.bindVertexArray(this.vao);
        gl.drawElements(this.primitive, this.indexCount, gl.UNSIGNED_SHORT, 0);
        gl.bindVertexArray(null);
    }

    /** Libera VAO, VBO e IBO. */
    dispose() {
        const gl = this.gl;
        if (this.vao) gl.deleteVertexArray(this.vao);
        if (this.vbo) gl.deleteBuffer(this.vbo);
        if (this.ibo) gl.deleteBuffer(this.ibo);
        this.vao = this.vbo = this.ibo = null;
    }
}
