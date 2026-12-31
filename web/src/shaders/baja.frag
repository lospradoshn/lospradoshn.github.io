in vec2 vQ;
uniform sampler2D uImg;
uniform vec4 uTx;   // 1/ancho, 1/alto de la imagen de origen; z: primera pasada
out vec4 o;
void main() {
  vec2 t = uTx.xy;
  vec3 a = texture(uImg, vQ).rgb * 4.;
  vec3 b = texture(uImg, vQ + t * vec2(-1., -1.)).rgb + texture(uImg, vQ + t * vec2(1., -1.)).rgb + texture(uImg, vQ + t * vec2(-1., 1.)).rgb + texture(uImg, vQ + t).rgb;
  vec3 c = texture(uImg, vQ + t * vec2(-2., 0.)).rgb + texture(uImg, vQ + t * vec2(2., 0.)).rgb + texture(uImg, vQ + t * vec2(0., -2.)).rgb + texture(uImg, vQ + t * vec2(0., 2.)).rgb;
  vec3 r = (a + b * 2. + c) / 16.;
  if (uTx.z > .5) r = clamp(r, vec3(0.), vec3(24.));
  o = vec4(r, 1.);
}
