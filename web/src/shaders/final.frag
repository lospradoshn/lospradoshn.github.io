in vec2 vQ;
uniform sampler2D uImg;
uniform sampler2D uBrillo;
uniform sampler2D uBorroso;
uniform sampler2D uOtra;
uniform vec4 uFoco;   // centro vertical, medio ancho nítido, fuerza del desenfoque, viñeta
uniform vec4 uAstroP; // sol en pantalla xy, fuerza de los rayos
out vec4 o;

vec3 agx(vec3 v) {
  const mat3 m = mat3(.842479062253094, .0423282422610123, .0423756549057051, .0784335999999992, .878468636469772, .0784336, .0792237451477643, .0791661274605434, .879142973793104);
  v = clamp((log2(max(m * v, vec3(1e-10))) + 12.47393) / 16.5, 0., 1.);
  vec3 x2 = v * v, x4 = x2 * x2;
  return 15.5 * x4 * x2 - 40.14 * x4 * v + 31.96 * x4 - 6.868 * x2 * v + .4298 * x2 + .1191 * v - .00232;
}
vec3 agxFin(vec3 v) {
  // Más contraste y color que el AgX neutro: la maqueta debe verse viva, no lavada.
  v = pow(max(v, 0.), vec3(1.24));
  v = mix(vec3(gris(v)), v, 1.12);
  const mat3 m = mat3(1.19687900512017, -.0528968517574562, -.0529716355144438, -.0980208811401368, 1.15190312990417, -.0980434501171241, -.0990297440797205, -.0989611768448433, 1.15107367264116);
  return m * v;
}

void main() {
  vec3 c = texture(uImg, vQ).rgb;
  float lejos = max(abs(vQ.y - uFoco.x) - uFoco.y, 0.) * uFoco.z;
  if (lejos > .01) {
    vec3 b = texture(uBorroso, vQ).rgb;
    c = mix(c, b, smoothstep(0., .5, lejos));
  }
  vec3 br = texture(uBrillo, vQ).rgb;
  c = mix(c, br, mix(.045, .085, NOCHE));
  // Rayos entre las ramas cuando el sol queda en cuadro.
  if (uAstroP.z > .01) c += texture(uOtra, vQ).rgb * uAstroP.z;
  vec2 e = vQ - .5;
  c *= 1. - dot(e, e) * uFoco.w;
  c = agxFin(agx(c * uHalo.w));
  c += (h12(gl_FragCoord.xy + fract(TIEMPO) * 61.) - .5) / 200.;
  o = vec4(c, 1.);
}
