/**
 * Inicializa contexto WebGL2 num canvas.
 * @param {string} canvasId - id do elemento canvas
 * @returns {{ gl: WebGL2RenderingContext, canvas: HTMLCanvasElement }}
 */
export function initGL(canvasId) {
    const canvas = document.getElementById(canvasId);
    if (!canvas) throw new Error(`Canvas #${canvasId} not found`);

    const gl = canvas.getContext('webgl2');
    if (!gl) throw new Error('WebGL2 not supported');

    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(0, 0, 0, 1);
    gl.clear(gl.COLOR_BUFFER_BIT);

    return { gl, canvas };
}
