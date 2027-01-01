// Pinta el mapa del suelo una sola vez: distancias a calles y senderos, de qué calle es cada punto y luz de los postes.
in vec2 vQ;
uniform sampler2D uAlturas;
layout(location = 0) out vec4 oA;
layout(location = 1) out vec4 oB;

float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }

// Distancia a la orilla de la calzada, con las esquinas redondeadas.
float calzada(vec2 p) {
  float d = 1e5;
  ivec2 r = ivec2(uD[CALLES].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 s = uD[r.x + i * 4];
    d = smin(d, seg(p, s.xy, s.zw) - uD[r.x + i * 4 + 1].x, 6.5);
  }
  return smin(d, seg(p, uD[BOCA].xy, uD[BOCA].zw) - uD[CUADRO].w, 6.5);
}

void main() {
  vec2 p = uD[CUADRO].xy + vQ * uD[CUADRO].z;
  // Las dos calles más cercanas: la primera es la dueña del punto; la segunda dice si hay un cruce al lado.
  float d = calzada(p), e1 = 1e5, e2 = 1e5, cual = 0.;
  ivec2 r = ivec2(uD[CALLES].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 s = uD[r.x + i * 4];
    float e = seg(p, s.xy, s.zw) - uD[r.x + i * 4 + 1].x;
    if (e < e1) { e2 = e1; e1 = e; cual = float(i); } else e2 = min(e2, e);
  }
  // En las esquinas la distancia crece más despacio; se corrige para que bordillo y acera midan igual en todas partes.
  if (d > -1.2 && d < 4.) {
    const float E = .05;
    float g = length(vec2(calzada(p + vec2(E, 0.)) - calzada(p - vec2(E, 0.)), calzada(p + vec2(0., E)) - calzada(p - vec2(0., E)))) / (2. * E);
    d = mix(d, d / max(g, .15), smoothstep(-1.2, -.3, d));
  }
  float t = 1e5;
  r = ivec2(uD[SENDEROS].xy);
  for (int i = 0; i < r.y; i++) t = smin(t, seg(p, uD[r.x + i].xy, uD[r.x + i].zw) - uD[SENDEROS].z, 1.6);
  // Anillos (con medio ancho) y plazas (con medio ancho 0).
  r = ivec2(uD[ANILLOS].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 a = uD[r.x + i];
    float e = length(p - a.xy) - a.z;
    t = smin(t, a.w > 0. ? abs(e) - a.w : e, a.w > 0. ? 1.6 : 1.2);
  }
  oA = vec4(d, t, cual, e2 - max(e1, 0.));

  float v = 1e5;
  r = ivec2(uD[VIAS].xy);
  for (int i = 0; i < r.y; i++) v = min(v, seg(p, uD[r.x + i * 2].xy, uD[r.x + i * 2].zw) - uD[r.x + i * 2 + 1].x);
  float c = 1e5;
  bool dentro = false;
  r = ivec2(uD[CONTORNO].xy);
  for (int i = 0, j = r.y - 1; i < r.y; j = i++) {
    vec2 a = uD[r.x + i].xy, b = uD[r.x + j].xy;
    c = min(c, seg(p, a, b));
    if ((a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x) dentro = !dentro;
  }
  // Del muro hacia adentro es negativo. La entrada, afuera, también se cuida.
  c = dentro ? -c : c;
  vec2 q = abs(p - uD[ANTESALA].xy) - uD[ANTESALA].zw + 3.;
  c = min(c, length(max(q, 0.)) + min(max(q.x, q.y), 0.) - 3.);

  // Sobre losas, rampas y entradas de concreto no crece césped. Se marca con una distancia a las vías que no puede ser.
  float losa = textureLod(uAlturas, vQ, 0.).r;
  if (v > 3.) v = losa > .012 && losa < .24 ? 100. : min(v, 50.);

  float l = 0.;
  r = ivec2(uD[LAMPARAS].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 a = uD[r.x + i];
    float e = length(p - a.xy) / a.z;
    float f = sat(1. - e * e * .11);
    l += a.w * f * f / (1. + e * e * 1.6);
  }
  // Sombra de contacto: cuánto sobresale lo que hay alrededor.
  float ao = 0.;
  for (int i = 0; i < 40; i++) {
    float a = float(i) * 2.39996, r = sqrt(float(i) + .5) / 6.3;
    vec2 q = vQ + vec2(cos(a), sin(a)) * r * r * 7.5 / uD[CUADRO].z;
    ao += sat(textureLod(uAlturas, q, 1.).r * .42) * (1.15 - r);
  }
  oB = vec4(v, l, c, sat(ao / 17.));
}
