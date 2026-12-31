in vec2 vUV;
uniform sampler2D uHojas;
void main() { if (texture(uHojas, vUV).a < .42) discard; }
