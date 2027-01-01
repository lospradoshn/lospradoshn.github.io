// Cables, alambres y cadenas: un cuadro entre dos puntos, de cara a la pantalla y nunca más angosto que un punto.
// Lo que le falta de ancho lo pierde en opacidad, así no tiembla de lejos.
layout(location = 0) in vec4 iA;  // un extremo y el ancho en metros
layout(location = 1) in vec4 iB;  // el otro extremo y el tono
uniform mat4 uProy;
out vec3 vC;
out vec3 vL;                      // distancia al eje y medio ancho en puntos, opacidad
void main() {
  vec4 a = uProy * vec4(iA.xyz, 1.), b = uProy * vec4(iB.xyz, 1.);
  const float N = .06;
  if (a.w < N && b.w < N) { gl_Position = vec4(2., 2., 2., 1.); return; }
  // Recorte contra el plano cercano, para que un extremo detrás de la cámara no voltee la línea.
  float ka = a.w < N ? (N - a.w) / (b.w - a.w) : 0., kb = b.w < N ? (N - b.w) / (a.w - b.w) : 0.;
  vec4 p = mix(a, b, ka), q = mix(b, a, kb);
  vec3 m = mix(mix(iA.xyz, iB.xyz, ka), mix(iB.xyz, iA.xyz, kb), float(gl_VertexID / 2));
  vec2 d = q.xy / q.w * uPant.xy - p.xy / p.w * uPant.xy;
  d = length(d) > 1e-4 ? normalize(d) : vec2(1., 0.);
  vec4 r = gl_VertexID < 2 ? p : q;
  float ancho = iA.w * uPant.y * .5 / (uArr.w * r.w), w = max(ancho, 1.1);
  float s = gl_VertexID % 2 == 0 ? -1. : 1., e = w * .5 + .6;
  r.xy += vec2(-d.y, d.x) * s * e * 2. * uPant.zw * r.w;
  gl_Position = r;
  vL = vec3(s * e, w * .5, min(ancho / w, 1.));
  vec3 c = mix(vec3(.014), vec3(.60), iB.w) * (uCielo.rgb * .95 + uLuzC.rgb * .34);
  vC = conNiebla(c, m);
}
