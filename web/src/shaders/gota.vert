// Lluvia: cada gota vive en una caja que acompaña a la cámara.
uniform mat4 uProy;
out vec2 vU;
out float vF;
void main() {
  vec3 h = vec3(h22(vec2(float(gl_InstanceID), 3.1)), h12(vec2(float(gl_InstanceID), 8.7)));
  vec3 caja = vec3(26., 15., 26.);
  float v = 13. + 4. * h.z;
  vec3 cae = vec3(uViento.x * uViento.z * 1.7, -v, uViento.y * uViento.z * 1.7);
  vec3 p = h.xzy * caja + cae * TIEMPO;
  vec3 o = uOjo.xyz + cross(uArr.xyz, uDer.xyz) * 9.;
  p = o + mod(p - o, caja) - caja * .5;
  int k = gl_VertexID;
  float y = k < 2 ? 0. : 1., x = k % 2 == 0 ? -1. : 1.;
  vec3 a = normalize(cae), l = normalize(cross(a, p - uOjo.xyz));
  float d = length(p - uOjo.xyz);
  p += a * (y - .5) * (.42 + .3 * h.x) + l * x * max(.0026, d * .00055);
  vU = vec2(x, y);
  vF = smoothstep(.6, 2.5, d) * smoothstep(17., 9., d) * step(0., p.y);
  gl_Position = uProy * vec4(p, 1.);
}
