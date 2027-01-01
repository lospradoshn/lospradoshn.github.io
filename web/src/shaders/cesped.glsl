// Color del césped en un punto y altura del terreno: los comparten el suelo y las briznas.
vec3 cesped(vec2 p, float seco) {
  float a = ru(p * .0093).b, b = ru(p * .041 + .3).b, c = ru(p * .27 + .7).g, d = ru(p * .0021 + .6).b;
  vec3 g = mix(vec3(.090, .134, .032), vec3(.146, .188, .052), a);
  g = mix(g, vec3(.205, .192, .082), smoothstep(.44, .80, b) * (.38 + seco));
  g = mix(g, vec3(.108, .160, .040), smoothstep(.55, .85, d) * .5);
  return g * (.80 + .40 * c);
}

float entre(float a, float b, float x) { return smoothstep(a, b, x); }
// Un punto visto desde la plaza: distancia y ángulo respecto al árbol grande.
vec2 enGradas(vec2 p) {
  vec2 q = p - PLAZA, e = normalize(GRANDE - PLAZA);
  return vec2(length(q), abs(atan(e.x * q.y - e.y * q.x, dot(q, e))));
}
// Radio del frente de cada grada a cierto ángulo.
vec3 frentes(float a) { a = a / 1.3; return vec3(8.2, 9.15, 10.1) + vec3(0., 1.7, 4.) * a * a; }
// La misma altura que `trazado::altura` en Rust: la colina de las gradas y el talud del parque del norte.
float altura(vec2 p) {
  float h = 0.;
  vec2 g = enGradas(p);
  if (g.x < 46.) {
    vec3 f = frentes(min(g.y, 1.6));
    float r = g.x;
    h = .33 * entre(f.x + .1, f.y - .1, r) + .38 * entre(f.y + .3, f.z - .1, r) + .15 * entre(f.z + .3, f.z + 1.15, r) + .24 * entre(f.z + 1.6, 22., r);
    float lejos = 1. - entre(11., 27., length(p - (GRANDE - normalize(GRANDE - PLAZA) * 4.)));
    h *= (1. - entre(1.12, 2.1, g.y)) * max(lejos, 1. - entre(14., 24., r));
  }
  if (p.x > -148. && p.x < -54. && p.y < -180.) {
    vec2 q = p - vec2(-123.4, -208.3), u = normalize(vec2(255., 85.5));
    float d = q.x * u.y - q.y * u.x - 5.95;
    h = max(h, .85 * entre(.6, 9., d) * (1. - entre(11.5, 15.5, d)) * entre(-147., -128., p.x) * (1. - entre(-70., -56., p.x)));
  }
  return h;
}
