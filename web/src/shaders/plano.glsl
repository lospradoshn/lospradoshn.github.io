// El plano de la residencial, igual que en `trazado.rs`. Las primeras filas dicen dónde empieza cada lista y cuántos
// elementos trae. Cada calle ocupa cuatro: sus dos extremos; medio ancho, orden de paso y dónde se corta; y la recta en
// que su concreto se junta con el de otra calle en cada punta (un punto y su normal). Cada sendero ocupa dos: el círculo
// que lo encierra y su medio ancho; y dónde empiezan y terminan sus piezas, losas por metro y dónde empieza a verse.
// Cada pieza, otras dos: sus extremos; y el centro del arco, su radio (0 si es recta) y los metros recorridos.
layout(std140) uniform Plano { vec4 uD[640]; };
#define CALLES 0
#define VIAS 1
#define CONTORNO 2
#define SENDEROS 3
#define LAMPARAS 4
#define ANILLOS 5
#define CUADRO 6
#define ANTESALA 7
#define BOCA 8
#define GRAVA 9
#define TIERRA 10

float seg(vec2 p, vec2 a, vec2 b) {
  vec2 q = p - a, r = b - a;
  return length(q - r * sat(dot(q, r) / dot(r, r)));
}
float cruz(vec2 a, vec2 b) { return a.x * b.y - a.y * b.x; }
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }

// Distancia de un punto al eje de una pieza de sendero, recta o arco.
float pieza(vec2 p, vec4 e, vec4 c) {
  if (c.z == 0.) return seg(p, e.xy, e.zw);
  vec2 q = p - c.xy;
  return cruz(e.xy - c.xy, q) * c.z >= 0. && cruz(q, e.zw - c.xy) * c.z >= 0. ? abs(length(q) - abs(c.z)) : min(length(p - e.xy), length(p - e.zw));
}
// Metros recorridos por el sendero hasta quedar a la par del punto.
float recorrido(vec2 p, vec4 e, vec4 c) {
  if (c.z == 0.) { vec2 r = e.zw - e.xy; float l = length(r); return c.w + clamp(dot(p - e.xy, r) / l, 0., l); }
  vec2 a = e.xy - c.xy, b = e.zw - c.xy, q = p - c.xy;
  float g = sign(c.z);
  return c.w + abs(c.z) * clamp(atan(cruz(a, q) * g, dot(a, q)), 0., atan(cruz(a, b) * g, dot(a, b)));
}

// Un punto visto desde los senderos: distancia al borde (negativa sobre el concreto), recorrido contado en losas, distancia
// a la costura con un anillo o una plaza, y a cuál pertenece.
vec4 senderos(vec2 p) {
  vec4 o = vec4(60., 0., 9., 0.), ficha = vec4(0.);
  ivec2 l = ivec2(uD[SENDEROS].xy);
  int mejor = -1;
  for (int i = 0; i < l.y; i++) {
    vec4 q = uD[l.x + i * 2];
    if (length(p - q.xy) > q.z) continue;
    vec4 k = uD[l.x + i * 2 + 1];
    for (int f = int(k.x), fin = int(k.y); f < fin; f += 2) {
      float e = pieza(p, uD[f], uD[f + 1]) - q.w;
      if (e < o.x) { o.x = e; o.w = float(i); mejor = f; ficha = k; }
    }
  }
  if (mejor >= 0) o.y = (recorrido(p, uD[mejor], uD[mejor + 1]) - ficha.w) * ficha.z;
  l = ivec2(uD[ANILLOS].xy);
  for (int i = 0; i < l.y; i++) {
    vec4 a = uD[l.x + i];
    vec2 q = p - a.xy;
    float r = length(q) - abs(a.z), e = a.w > 0. ? abs(r) - a.w : r;
    o.z = min(o.z, abs(e));
    // La plaza es una sola losa; los anillos llevan las suyas.
    if (e < 0.) { o.y = a.w > 0. ? (atan(q.y, q.x) / TAU + .5) * floor(TAU * a.z / 1.8 + .5) : .5; o.w = 20. + float(i); }
    o.x = smin(o.x, e, a.w > 0. ? 1.6 : .7);
  }
  return o;
}
