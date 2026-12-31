// Rayos: arrastra lo brillante del cielo desde el sol hacia afuera.
in vec2 vQ;
uniform sampler2D uImg;
uniform vec4 uAstroP;
out vec4 o;
void main() {
  vec2 dq = (uAstroP.xy - vQ) / 30. * .92, q = vQ + dq * h12(gl_FragCoord.xy);
  float s = 0.;
  for (int i = 0; i < 30; i++) {
    float f = float(i) / 30.;
    s += min(max(gris(texture(uImg, q).rgb) - 1.05, 0.), 2.) * (1. - f * .7);
    q += dq;
  }
  float r = length((uAstroP.xy - vQ) * vec2(uPant.x * uPant.w, 1.));
  o = vec4(uHalo.rgb / max(gris(uHalo.rgb), .1) * s / 30. * exp(-r * 1.5), 1.);
}
