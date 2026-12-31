in float vB;
out vec4 o;
void main() {
  float r = length(gl_PointCoord * 2. - 1.);
  float a = (exp(-r * r * 9.) * 3.2 + exp(-r * 3.4) * .35 * (1. - r)) * vB * step(r, 1.);
  o = vec4(vec3(.72, 1., .28) * a, 0.);
}
