// Praditos. Cada copia de una pieza con pelo es una capa más afuera que la anterior: iT.x dice cuál, de 0 a 1.
layout(location = 0) in vec3 aP;
layout(location = 1) in vec4 aN;
layout(location = 2) in vec4 aC;
layout(location = 3) in vec2 aUV;
layout(location = 4) in uvec4 aM;
layout(location = 5) in vec4 iA;
layout(location = 6) in vec4 iB;
layout(location = 7) in vec4 iC;
layout(location = 8) in vec4 iT;
uniform mat4 uProy;
uniform vec4 uOpc;    // yz: dobla la cola
out vec3 vP;
out vec3 vN;
out vec3 vL;          // lugar sobre la piel, antes de levantar la capa: ahí nace cada pelo
out vec3 vNL;
out vec3 vT;          // hacia dónde cae el pelo
out vec4 vC;
out vec2 vUV;
out float vLargo;
out float vSol;
out vec4 vNie;         // la niebla: color que agrega y cuánto deja pasar
out vec2 vPiso;        // luz de lámparas y sombra de contacto
flat out uvec4 vM;
flat out float vCapa;

vec3 gira(vec3 v) { return vec3(dot(iA.xyz, v), dot(iB.xyz, v), dot(iC.xyz, v)); }

void main() {
  vec3 p = aP, n = normalize(aN.xyz);
  float s = sat(aP.y / .75);
  p.xz += uOpc.yz * s * s;
  // El peinado viene en dos números: x y z, con 4 de más en x si y es negativa.
  float baja = aUV.x > 2. ? -1. : 1.;
  vec2 u = vec2(aUV.x > 2. ? aUV.x - 4. : aUV.x, aUV.y);
  vec3 c = vec3(u.x, baja * sqrt(max(1. - dot(u, u), 0.)), u.y);
  // Los ojos usan la luz y el peinado para otra cosa.
  vLargo = aC.a < .3 ? 0. : float(aM.z) / 255. * .06;
  float k = iT.x;
  // Sale de la piel y se va acostando hacia donde está peinado, con un soplo de viento en las puntas.
  vec3 soplo = vec3(sin(TIEMPO * 2.3 + aP.y * 11.), 0., cos(TIEMPO * 1.9 + aP.x * 9.)) * (.10 + .10 * min(uViento.z, 1.5));
  p += vLargo * k * (n * (1. - .36 * k) + c * (.70 * k) + soplo * k);
  vec4 q = vec4(p, 1.);
  vP = vec3(dot(iA, q), dot(iB, q), dot(iC, q));
  vN = gira(n);
  vT = gira(c);
  vL = aP;
  vNL = n;
  vC = aC;
  vUV = aUV;
  vM = aM;
  vCapa = k;
  // Sombra, niebla y lámparas se calculan por vértice: son muchas capas y cada una las necesita.
  vSol = sombraV(vP) * bajoNube(vP.xz);
  vec3 n0 = conNiebla(vec3(0.), vP);
  vNie = vec4(n0, conNiebla(vec3(1.), vP).g - n0.g);
  vPiso = mapaB(vP.xz).ga;
  gl_Position = uProy * vec4(vP, 1.);
}
