layout(location = 0) in vec4 aP;     // lugar en el árbol, tamaño
layout(location = 1) in vec4 aN;     // volumen de la copa; w = profundidad
layout(location = 2) in uvec4 aX;    // giro, figura, matiz, fase
layout(location = 5) in vec4 iA;
layout(location = 6) in vec4 iB;
layout(location = 7) in vec4 iC;
layout(location = 8) in vec4 iT;
uniform mat4 uProy;
uniform vec4 uCaraD;                 // derecha y arriba de quien mira (cámara o luz)
uniform vec4 uCaraA;
uniform float uTotal;                // ramilletes del árbol completo
out vec2 vUV;
#ifdef LUZ
out vec3 vN;
out vec3 vK;                         // tinte
out vec3 vAmb;                       // luz del cielo y lámparas
out vec3 vDir;                       // luz directa
out vec3 vTras;                      // luz que atraviesa la hoja
out vec4 vNie;                       // neblina: color y cuánto tapa
#else
out vec3 vP;
#endif
float brote(float orden) { float x = sat((uSuelo.w * 1.08 - orden) / .07); return x * x * (3. - 2. * x); }
void main() {
  vec4 q = vec4(aP.xyz, 1.);
  float nivel = floor(iT.w * .5), orden = iT.w - 2. * nivel;
  float e = orden > 0. ? brote(orden) : 1.;
  // De lejos se dibujan menos ramilletes, más grandes; los del borde se encogen para que no brinquen.
  nivel = nivel <= 0. ? 1. : nivel / 64.;
  float turno = (float(gl_VertexID / 4) + .5) / uTotal;
  float crece = nivel >= 1. ? 1. : smoothstep(nivel, nivel * .8, turno) / sqrt(nivel);
  float esc = length(vec3(iA.x, iB.x, iC.x));
  vec3 c = vec3(dot(iA.xyz, q.xyz * e) + iA.w, dot(iB.xyz, q.xyz * e) + iB.w, dot(iC.xyz, q.xyz * e) + iC.w);
  vec4 r = vec4(aX) / 255.;
  // Viento: el árbol entero cede y cada ramillete tiembla por su cuenta.
  float f = r.w * TAU, v = uViento.z;
  float ola = ru((c.xz - uViento.xy * TIEMPO * (2. + v * .5)) * .006).b - .38;
  float h = max(c.y - iB.w, 0.);
  c.xz += uViento.xy * (v * h * (.0016 + .0060 * ola));
  c += vec3(sin(TIEMPO * 2.1 + f), .6 * sin(TIEMPO * 2.7 + f * 1.7), cos(TIEMPO * 1.8 + f * 2.3)) * (.010 + .012 * v) * aP.w * (.35 + ola);
  int k = gl_VertexID & 3;
  vec2 u = vec2(k == 1 || k == 2 ? 1. : 0., k >= 2 ? 1. : 0.);
  float a = r.x * TAU + sin(TIEMPO * 1.3 + f) * .035 * v;
  vec2 g = mat2(cos(a), sin(a), -sin(a), cos(a)) * (u * 2. - 1.);
  vec3 D = uCaraD.xyz, A = uCaraA.xyz, F = cross(D, A);
  D = normalize(D + F * (fract(r.x * 7.31 + r.w) - .5) * 1.5);
  A = normalize(A + F * (fract(r.w * 5.77 + r.z) - .5) * 1.5);
  vec3 P = c + (D * g.x + A * g.y) * aP.w * esc * e * crece * .5;
  float fig = float(aX.y);
  vUV = (vec2(mod(fig, 2.), floor(fig * .5)) + .015 + u * .97) * .5;
#ifdef LUZ
  // Toda la luz se calcula aquí, por esquina: el dibujo de cada hoja queda casi gratis.
  vN = normalize(vec3(dot(iA.xyz, aN.xyz), dot(iB.xyz, aN.xyz), dot(iC.xyz, aN.xyz)));
  float m = r.z;
  vec3 t = mix(vec3(.90, .98, .74), vec3(1.16, 1.06, .84), m);
  if (fract(m * 13.7) > .93) t = vec3(1.45, 1.10, .55);
  vK = t * iT.rgb;
  vec3 V = normalize(uOjo.xyz - P), L = uLuz.xyz;
  float dentro = 1. - max(aN.w, 0.) * .80, nl = dot(vN, L);
  float s = sombraV(P + V * .25) * bajoNube(P.xz);
  vDir = uLuzC.rgb * s;
  vAmb = ambiente(vN) * dentro * .95 + lamparas(mapaB(P.xz).g * .55, P.y - 2., .7) + bombillos(P) * .75 * (.4 + .6 * r.w);
  // Las hojas a contraluz se encienden en verde claro.
  vTras = vec3(1.35, 1.20, .45) * uLuzC.rgb * ((pow(sat(dot(-V, L) * .5 + .5), 5.) * .85 + .16 * sat(-nl)) * s * (.4 + .6 * dentro));
  vec3 q0 = vec3(0.), q1 = vec3(1.);
  q0 = conNiebla(q0, P);
  q1 = conNiebla(q1, P);
  vNie = vec4(q0, q1.g - q0.g);
#else
  vP = P;
#endif
  gl_Position = e <= 0. || crece <= 0. ? vec4(2., 2., 2., 1.) : uProy * vec4(P, 1.);
}
