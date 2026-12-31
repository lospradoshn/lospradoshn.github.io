in vec2 vUV;
in vec3 vN;
in vec3 vK;
in vec3 vAmb;
in vec3 vDir;
in vec3 vTras;
in vec4 vNie;
uniform sampler2D uHojas;
uniform vec4 uVerde;    // color base; w: 1 si hay muestras múltiples
out vec4 o;
void main() {
  vec4 h = texture(uHojas, vUV);
  // Al reducirse, la figura pierde bordes: se compensa para que la copa no se vuelva rala de lejos.
  vec2 dx = dFdx(vUV) * 512., dy = dFdy(vUV) * 512.;
  float a = h.a * (1. + max(.5 * log2(max(dot(dx, dx), dot(dy, dy))), 0.) * .24);
  if (uVerde.w > .5) { a = (a - .5) / max(fwidth(a), .02) + .5; if (a < .04) discard; }
  else { if (a < .5) discard; a = 1.; }
  vec3 N = normalize(vN + (h.b - .5) * .55 * uDer.xyz + (h.g - .5) * .4 * uArr.xyz);
  vec3 c = uVerde.rgb * vK * (.50 + .95 * h.r) * (.80 + .40 * h.g);
  float d = sat((dot(N, uLuz.xyz) + .32) / 1.32);
  vec3 r = c * (vDir * d + vAmb + vTras);
  o = vec4(r * vNie.w + vNie.rgb, a);
}
