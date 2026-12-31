// Color del césped en un punto y altura del terreno: los comparten el suelo y las briznas.
vec3 cesped(vec2 p, float seco) {
  float a = ru(p * .0093).b, b = ru(p * .041 + .3).b, c = ru(p * .27 + .7).g, d = ru(p * .0021 + .6).b;
  vec3 g = mix(vec3(.090, .134, .032), vec3(.146, .188, .052), a);
  g = mix(g, vec3(.205, .192, .082), smoothstep(.44, .80, b) * (.38 + seco));
  g = mix(g, vec3(.108, .160, .040), smoothstep(.55, .85, d) * .5);
  return g * (.80 + .40 * c);
}

const vec2 PLAZA = vec2(206.5, -27.5), GRANDE = vec2(190., -11.);
float entre(float a, float b, float x) { return smoothstep(a, b, x); }
// La misma loma que `trazado::altura` en Rust.
float altura(vec2 p) {
  vec2 q = p - PLAZA;
  float r = length(q);
  if (r > 46.) return 0.;
  vec2 e = normalize(GRANDE - PLAZA);
  float g = abs(atan(q.x * e.y - q.y * e.x, dot(q, e)));
  float frente = entre(11.4, 12.3, r);
  float costado = entre(6.5, 16., r) * (1. - entre(1.029, 1.113, g)) * frente + entre(6.5, 15., r) * entre(1.029, 1.176, g);
  return 1.22 * (1. - entre(.84, 1.8375, g)) * min(costado, 1.) * (1. - entre(11., 27., length(p - (GRANDE - e * 4.))));
}
