// Pinta el mapa del suelo una sola vez: distancias a calles y senderos, rumbo de las juntas y luz de los postes.
in vec2 vQ;
#define N_CALLES 17
#define N_SENDEROS 14
#define N_VIAS 11
#define N_CONTORNO 7
uniform vec4 uCalles[N_CALLES];
uniform float uMedio[N_CALLES];
uniform vec4 uSenderos[N_SENDEROS];
uniform vec4 uVias[N_VIAS];
uniform float uVMedio[N_VIAS];
uniform vec2 uContorno[N_CONTORNO];
uniform vec4 uLamp[104];   // lugar xz, alcance, fuerza
uniform int uLamparas;
uniform vec4 uCirculo;     // centro, radio, medio ancho
uniform vec3 uPlaza;
uniform vec3 uCuadroMapa;  // esquina y lado
uniform sampler2D uAlturas;
layout(location = 0) out vec4 oA;
layout(location = 1) out vec4 oB;

float seg(vec2 p, vec2 a, vec2 b) {
  vec2 q = p - a, r = b - a;
  return length(q - r * sat(dot(q, r) / dot(r, r)));
}
float smin(float a, float b, float k) { float h = max(k - abs(a - b), 0.) / k; return min(a, b) - h * h * k * .25; }

void main() {
  vec2 p = uCuadroMapa.xy + vQ * uCuadroMapa.z;
  float d = 1e5, cerca = 1e5, rumbo = 0., eje = 0.;
  for (int i = 0; i < N_CALLES; i++) {
    vec4 s = uCalles[i];
    float e = seg(p, s.xy, s.zw) - uMedio[i];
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
  for (int i = 0; i < N_SENDEROS; i++) t = smin(t, seg(p, uSenderos[i].xy, uSenderos[i].zw) - .95, 1.6);
  t = smin(t, abs(length(p - uCirculo.xy) - uCirculo.z) - uCirculo.w, 1.6);
  t = smin(t, length(p - uPlaza.xy) - uPlaza.z, 1.2);
  oA = vec4(d, t, rumbo, eje);

  float v = 1e5;
  for (int i = 0; i < N_VIAS; i++) v = min(v, seg(p, uVias[i].xy, uVias[i].zw) - uVMedio[i]);
  float c = 1e5;
  bool dentro = false;
  for (int i = 0, j = N_CONTORNO - 1; i < N_CONTORNO; j = i++) {
    vec2 a = uContorno[i], b = uContorno[j];
    c = min(c, seg(p, a, b));
    if ((a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x) dentro = !dentro;
  }
  float l = 0.;
  for (int i = 0; i < uLamparas; i++) {
    float r = length(p - uLamp[i].xy) / uLamp[i].z;
    float q = sat(1. - r * r * .11);
    l += uLamp[i].w * q * q / (1. + r * r * 1.6);
  }
  // Sombra de contacto: cuánto sobresale lo que hay alrededor.
  float ao = 0.;
  for (int i = 0; i < 40; i++) {
    float a = float(i) * 2.39996, r = sqrt(float(i) + .5) / 6.3;
    vec2 q = vQ + vec2(cos(a), sin(a)) * r * r * 7.5 / uCuadroMapa.z;
    ao += sat(texture(uAlturas, q).r * .42) * (1.15 - r);
  }
  oB = vec4(v, l, dentro ? -c : c, sat(ao / 17.));
}
