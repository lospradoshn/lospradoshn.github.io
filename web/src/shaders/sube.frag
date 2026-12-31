in vec2 vQ;
uniform sampler2D uImg;
uniform vec4 uTx;
out vec4 o;
void main() {
  vec2 t = uTx.xy * 1.1;
  vec3 r = texture(uImg, vQ).rgb * 4.;
  r += (texture(uImg, vQ + vec2(t.x, 0.)).rgb + texture(uImg, vQ - vec2(t.x, 0.)).rgb + texture(uImg, vQ + vec2(0., t.y)).rgb + texture(uImg, vQ - vec2(0., t.y)).rgb) * 2.;
  r += texture(uImg, vQ + t).rgb + texture(uImg, vQ - t).rgb + texture(uImg, vQ + vec2(t.x, -t.y)).rgb + texture(uImg, vQ - vec2(t.x, -t.y)).rgb;
  o = vec4(r / 16. * uTx.w, 1.);
}
