in vec3 vC;
in vec3 vL;
out vec4 o;
void main() {
  float a = sat(vL.y + .5 - abs(vL.x)) * vL.z;
  o = vec4(vC * a, a);
}
