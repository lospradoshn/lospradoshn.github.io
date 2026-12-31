in vec2 vUV;
uniform sampler2D uRotulo;
uniform vec2 uLejos;
out vec4 o;
void main() {
  float a = texture(uRotulo, vUV).r;
  a = sat((a - .5) / max(fwidth(a), .001) + .5) * uLejos.y;
  vec3 c = mix(vec3(2.7), vec3(1.05, 1.02, .98), NOCHE);
  o = vec4(c * a, a);
}
