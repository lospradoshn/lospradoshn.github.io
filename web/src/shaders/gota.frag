in vec2 vU;
in float vF;
out vec4 o;
void main() {
  // Con varias muestras por punto, vU puede salirse apenas del borde: sin el máximo daría negativo.
  float a = max(1. - vU.x * vU.x, 0.) * max(sin(vU.y * 3.1416), 0.) * vF;
  o = vec4((uCielo.rgb * .55 + uHoriz.rgb * .16 + vec3(.006)) * a, a * .10);
}
