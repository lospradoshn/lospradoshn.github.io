centroid in vec3 vC;
centroid in vec3 vP;
centroid in vec2 vL;
uniform sampler2D uMapaB;
out vec4 o;
void main() {
  float l = texture(uMapaB, (vP.xz - uMapa.xy) * uMapa.z).g;
  vec3 r = vC * (uLuzC.rgb * (vL.x + vL.y * vec3(1.1, 1.0, .5)) + uCielo.rgb * .92 + vec3(1., .66, .34) * l * NOCHE * 1.15);
  o = vec4(conNiebla(r, vP), 1.);
}
