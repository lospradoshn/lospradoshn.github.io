// Altura de lo construido, vista desde arriba; las copas pesan menos porque dejan pasar luz.
in vec3 vP;
out vec4 o;
void main() { o = vec4(max(vP.y, 0.)); }
