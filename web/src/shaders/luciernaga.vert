// Luciérnagas: puntos que vagan cerca del árbol y de los senderos, y parpadean cada uno a su ritmo.
uniform mat4 uProy;
out float vB;
void main() {
  float i = float(gl_InstanceID);
  vec2 h = h22(vec2(i, 1.7)), g = h22(vec2(i, 9.3));
  float t = TIEMPO * (.12 + .1 * g.x);
  vec2 c = mix(vec2(196., -26.), vec2(176., -58.), step(.62, g.y));
  vec2 p = c + (sqrt(h.x) * 27.) * vec2(cos(h.y * TAU), sin(h.y * TAU));
  p += vec2(sin(t * 2.1 + h.x * 30.), cos(t * 1.7 + h.y * 30.)) * 2.2;
  vec3 q = vec3(p.x, .5 + 2.6 * g.x * g.x + .5 * sin(t * 3. + i), p.y);
  float f = fract(TIEMPO * (.16 + .1 * g.y) + h.x * 7.);
  vB = smoothstep(0., .12, f) * smoothstep(.42, .2, f) * smoothstep(.55, 1., NOCHE) * (1. - LLUVIA);
  gl_Position = uProy * vec4(q, 1.);
  gl_PointSize = clamp(uPant.y * .060 / gl_Position.w, 2., 26.);
}
