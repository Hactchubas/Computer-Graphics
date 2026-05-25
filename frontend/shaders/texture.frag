#version 300 es
precision mediump float;

in vec2 v_texcoord;
out vec4 fragColor;
uniform sampler2D u_texture;
uniform vec2 u_grid_size;

void main() {
    vec4 color = texture(u_texture, v_texcoord);

    if (u_grid_size.x > 0.0 && u_grid_size.y > 0.0) {
        vec2 cell = fract(v_texcoord * u_grid_size);
        float lw = 0.04;
        if (cell.x < lw || cell.y < lw) {
            color.rgb *= 0.35;
        }
    }

    fragColor = color;
}
