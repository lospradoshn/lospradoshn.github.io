layout(location = 0) in vec3 aP;
layout(location = 1) in vec4 aN;
layout(location = 2) in vec4 aC;
layout(location = 3) in vec2 aUV;
layout(location = 4) in uvec4 aM;
layout(location = 5) in vec4 iA;
layout(location = 6) in vec4 iB;
layout(location = 7) in vec4 iC;
layout(location = 8) in vec4 iT;
uniform mat4 uProy;   // vista principal o una de las de sombra
uniform vec4 uOpc;    // x: mece como planta; yz: dobla la cola de Praditos
out vec3 vP;
out vec3 vN;
out vec4 vC;
out vec2 vUV;
flat out uvec4 vM;
flat out vec3 vT;

// Las casas y los jardines brotan del suelo cuando les toca.
float brote(float orden) {
  float x = sat((uSuelo.w * 1.08 - orden) / .07);
  return x <= 0. ? 0. : 1. + pow(1. - x, 2.) * (sin(x * 9.) * .22 - 1. + x) ;
}

void main() {
  vec3 p = aP;
  if (aM.y > 0u) p.y *= brote(float(aM.y - 1u) / 254.);
  float orden = iT.w - 2. * floor(iT.w * .5);
  float e = orden > 0. ? brote(orden) : 1.;
  p *= e;
  // Las hojas de palma (seto delgado y alto) se mecen con el viento.
  if (aM.x == 10u) {
    float f = iA.w * .37 + iC.w * .21;
    p.xz += uViento.xy * uViento.z * p.y * p.y * (.6 + .4 * sin(TIEMPO * 1.7 + f)) * .0035;
  }
  if (uOpc.w > 0. && aUV.y == 7.) p.y += abs(p.z) * sin(TIEMPO * 7.5 + iA.w * .7) * .55 * (.4 + abs(p.z));
  float s = sat(aP.y / .75);
  if (aM.x == 11u) p.xz += uOpc.yz * s * s;
  vec4 q = vec4(p, 1.);
  vP = vec3(dot(iA, q), dot(iB, q), dot(iC, q));
  vN = vec3(dot(iA.xyz, aN.xyz), dot(iB.xyz, aN.xyz), dot(iC.xyz, aN.xyz));
  vC = aC;
  vUV = aUV;
  vM = aM;
  vT = iT.rgb;
  gl_Position = uProy * vec4(vP, 1.);
  if (e <= 0. || (aM.y > 0u && brote(float(aM.y - 1u) / 254.) <= 0.)) gl_Position = vec4(2., 2., 2., 1.);
}
