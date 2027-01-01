#version 300 es
precision highp float;
precision highp int;
precision highp sampler2DArrayShadow;

// Datos del cuadro, iguales para todos los sombreadores.
layout(std140) uniform Cuadro {
  mat4 uVP;
  mat4 uInv;
  mat4 uS0;
  mat4 uS1;
  vec4 uOjo;     // cámara; w = segundos
  vec4 uDer;     // derecha de la cámara; w = media apertura horizontal
  vec4 uArr;     // arriba de la cámara; w = media apertura vertical
  vec4 uLuz;     // hacia la luz principal; w = fuerza de la sombra
  vec4 uLuzC;    // su color; w = noche
  vec4 uAstro;   // hacia el sol (o la luna de noche); w = 1 si es el sol
  vec4 uLuna;    // hacia la luna; w = fase
  vec4 uCenit;   // w = nubes
  vec4 uHoriz;   // w = densidad de la niebla
  vec4 uHSol;    // w = lluvia
  vec4 uCielo;   // luz del cielo; w = suelo mojado
  vec4 uSuelo;   // luz que rebota; w = avance de las casas
  vec4 uHalo;    // w = exposición
  vec4 uViento;  // xz hacia dónde sopla, fuerza, recorrido de las nubes
  vec4 uMapa;    // esquina xz del mapa, 1/lado, metros por texel de la sombra cercana
  vec4 uPant;    // ancho, alto y sus inversos
  vec4 uCorre;   // corrimiento del centro de la imagen
};
uniform sampler2D uRuido;

#define TIEMPO uOjo.w
#define NOCHE uLuzC.w
#define LLUVIA uHSol.w
#define MOJADO uCielo.w
const float TAU = 6.28318530718;
const vec2 PLAZA = vec2(206.5, -27.5), GRANDE = vec2(190., -11.);  // la plaza redonda y el árbol grande

float sat(float x) { return clamp(x, 0., 1.); }
vec3 lin(vec3 c) { return c * (c * (c * .305306011 + .682171111) + .012522878); }
float gris(vec3 c) { return dot(c, vec3(.2126, .7152, .0722)); }
float h12(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec2 h22(vec2 p) { vec3 q = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); q += dot(q, q.yzx + 33.33); return fract((q.xx + q.yz) * q.zy); }
float h13(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
vec4 ru(vec2 p) { return texture(uRuido, p); }

// Color del cielo en una dirección, sin nubes ni disco solar.
vec3 cieloBase(vec3 d) {
  float h = max(d.y, 0.);
  vec3 c = mix(uHoriz.rgb, uCenit.rgb, pow(1. - exp(-h * 3.1), .74));
  // El máximo evita elevar a potencia un número apenas negativo, que da NaN justo al lado opuesto del sol.
  float az = max(dot(normalize(d.xz + 1e-5), normalize(uAstro.xz + 1e-5)) * .5 + .5, 0.);
  c = mix(c, uHSol.rgb, pow(az, 3.4) * exp(-h * 6.2) * uAstro.w);
  float m = max(dot(d, uAstro.xyz), 0.);
  return c + uHalo.rgb * (pow(m, 5.) * .030 + pow(m, 40.) * .085);
}

// Neblina más densa abajo: las montañas se apagan desde el pie.
vec3 conNiebla(vec3 c, vec3 p) {
  vec3 v = p - uOjo.xyz;
  float d = length(v);
  vec3 r = v / d;
  float k = v.y * .0021;
  float t = d * uHoriz.w * exp(-max(uOjo.y, 0.) * .0021) * (abs(k) > 1e-3 ? (1. - exp(-k)) / k : 1.);
  float f = 1. - exp(-t);
  return mix(c, cieloBase(vec3(r.x, max(r.y, .012), r.z)), f);
}

// Sombra que las nubes pasean sobre el suelo.
float bajoNube(vec2 p) {
  vec2 q = (p + uLuz.xz / max(uLuz.y, .2) * 900. + uViento.xy * uViento.w) / 5200.;
  float n = ru(q).b * .66 + ru(q * 2.9 + .37).b * .34;
  float u = mix(.74, .36, uCenit.w);
  return 1. - .55 * smoothstep(u, u + .14, n) * smoothstep(.08, .3, uCenit.w) * (1. - NOCHE) * (1. - smoothstep(.7, 1., uCenit.w));
}
