// Briznas de césped alrededor de la cámara. Cada una sale de su casilla del mundo, así no se mueven al caminar.
uniform mat4 uProy;
uniform vec4 uPasto;   // centro xz, separación, casillas por lado
uniform vec4 uPasto2;  // alcance interior (hueco), ancho de brizna, alto, _
// Se miden dentro de la brizna: en las muy chiquitas, el centro del punto cae afuera y el color saldría negro.
centroid out vec3 vC;
centroid out vec3 vP;
centroid out vec2 vL;  // luz directa, contraluz
void main() {
  int n = int(uPasto.w);
  vec2 cel = floor(uPasto.xy / uPasto.z) + vec2(float(gl_InstanceID % n), float(gl_InstanceID / n)) - uPasto.w * .5;
  vec2 a = h22(cel), b = h22(cel + 31.7);
  vec2 p = (cel + a) * uPasto.z;
  vec2 uv = (p - uMapa.xy) * uMapa.z;
  vec4 A = textureLod(uMapaA, uv, 0.), B = textureLod(uMapaB, uv, 0.);
  float medio = uPasto.z * uPasto.w * .5, r = length(p - uPasto.xy), d = length(p - uOjo.xz);
  float vive = step(.30, A.r) * (1. - step(1.02, A.r) * step(A.r, 2.40)) * step(.06, A.r > 2.35 ? smin(A.g, A.r - 2.35, 1.2) : A.g) * step(B.b, -.22) * step(B.r, 75.) * step(uPasto2.x, d);
  // Bajo el árbol grande casi no crece.
  float da = length(p - GRANDE);
  vive *= step(b.x, .18 + smoothstep(8., 16., da));
  // Entre las gradas y la plaza el césped es sintético; las gradas mismas son concreto.
  vec2 gr = enGradas(p);
  if (gr.x < 14.) { vec3 f = frentes(gr.y); vive *= 1. - step(gr.y, gr.x < f.y ? .84 : gr.x < f.z ? .95 : 1.10) * step(4.4, gr.x) * step(gr.x, f.z + 1.); }
  // Ni sobre la grava donde se parquea.
  ivec2 lg = ivec2(uD[GRAVA].xy);
  for (int i = 1; i < lg.y; i++) vive *= step(uD[lg.x + i].z - uD[lg.x + i].w * .6 * b.x, length(p - uD[lg.x + i].xy));
  float alto = uPasto2.z * (.55 + .75 * b.y) * (.75 + .6 * ru(p * .21).b) * (1. - smoothstep(medio * .72, medio, r)) * vive;
  int k = gl_VertexID;
  float y = k < 2 ? 0. : k < 4 ? .55 : 1.;
  float lado = k == 4 ? 0. : (k % 2 == 0 ? -1. : 1.) * (k < 2 ? 1. : .72);
  float g = a.x * TAU;
  vec2 ancho = vec2(cos(g), sin(g)), cae = vec2(-ancho.y, ancho.x) * (b.x - .35) * .8;
  float ola = ru((p - uViento.xy * TIEMPO * 2.6) * .021).b - .4;
  cae += uViento.xy * uViento.z * (.10 + .55 * ola) + sin(TIEMPO * 2.3 + a.y * 9.) * .03 * uViento.z;
  vec3 q = vec3(p.x, altura(p), p.y);
  q.xz += ancho * lado * uPasto2.y * (.7 + .6 * b.y) + cae * y * y * alto;
  q.y += y * alto;
  vP = q;
  vec3 c = cesped(p, 0.) * mix(.42, 1.55, y) * (.82 + .36 * a.y);
  // Alguna florecita.
  if (b.x > .9915 && k >= 2) c = mix(vec3(.75, .72, .60), vec3(.80, .52, .05), step(.6, a.y)) * (.7 + .3 * y);
  vC = c * (1. - B.a * .6);
  float som = sombraV(q + vec3(0., .04, 0.)) * bajoNube(p);
  vec3 V = normalize(uOjo.xyz - q);
  vL = vec2((.30 + .70 * sat(uLuz.y)) * som, pow(sat(dot(-V, uLuz.xyz)), 3.) * som * y);
  gl_Position = alto <= .002 ? vec4(2., 2., 2., 1.) : uProy * vec4(q, 1.);
}
