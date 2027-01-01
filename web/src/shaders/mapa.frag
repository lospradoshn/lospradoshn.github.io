// Pinta el mapa del suelo una sola vez: distancias a calles y senderos, rumbo de las juntas y luz de los postes.
in vec2 vQ;
// Todo el plano en un solo bloque. Las primeras filas dicen dónde empieza cada lista y cuántos elementos trae.
layout(std140) uniform Plano { vec4 uD[400]; };
#define CALLES 0
#define VIAS 1
#define CONTORNO 2
#define SENDEROS 3
#define LAMPARAS 4
#define ANILLOS 5
#define CUADRO 6
#define ANTESALA 7
uniform sampler2D uAlturas;
layout(location = 0) out vec4 oA;
layout(location = 1) out vec4 oB;

float seg(vec2 p, vec2 a, vec2 b) {
  vec2 q = p - a, r = b - a;
  return length(q - r * sat(dot(q, r) / dot(r, r)));
}
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }

void main() {
  vec2 p = uD[CUADRO].xy + vQ * uD[CUADRO].z;
  float d = 1e5, cerca = 1e5, rumbo = 0., eje = 0.;
  ivec2 r = ivec2(uD[CALLES].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 s = uD[r.x + i * 2];
    float e = seg(p, s.xy, s.zw) - uD[r.x + i * 2 + 1].x;
    d = smin(d, e, 6.5);
    if (e < cerca) {
      cerca = e;
      vec2 u = normalize(s.zw - s.xy);
      if (u.y < 0.) u = -u;
      rumbo = atan(u.y, u.x);
      eje = (p.x - s.x) * -u.y + (p.y - s.y) * u.x;
    }
  }
  float t = 1e5;
  r = ivec2(uD[SENDEROS].xy);
  for (int i = 0; i < r.y; i++) t = smin(t, seg(p, uD[r.x + i].xy, uD[r.x + i].zw) - uD[SENDEROS].z, 1.6);
  // Anillos (con medio ancho) y plazoletas (con medio ancho 0).
  r = ivec2(uD[ANILLOS].xy);
  for (int i = 0; i < r.y; i++) {
    vec4 a = uD[r.x + i];
    float e = length(p - a.xy) - a.z;
    t = smin(t, a.w > 0. ? abs(e) - a.w : e, a.w > 0. ? 1.6 : 1.2);
  }
  oA = vec4(d, t, rumbo, eje);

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

  // Sobre losas y entradas de concreto no crece césped: queda apenas dentro del borde, sin que cambie el color del suelo.
  float losa = texture(uAlturas, vQ).r;
  if (losa > .014 && losa < .24) c = max(c, -.2);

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
    ao += sat(texture(uAlturas, q).r * .42) * (1.15 - r);
  }
  oB = vec4(v, l, c, sat(ao / 17.));
}
