in vec3 vP;
in vec2 vUV;
uniform sampler2D uHojas;
out vec4 o;
void main() { if (texture(uHojas, vUV).a < .4) discard; o = vec4(max(vP.y, 0.) * .11); }
