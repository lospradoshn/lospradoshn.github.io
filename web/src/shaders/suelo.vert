layout(location = 0) in vec3 aP;
layout(location = 1) in vec4 aN;
uniform mat4 uProy;
out vec3 vP;
out vec3 vN;
void main() {
  vP = aP;
  vN = aN.xyz;
  gl_Position = uProy * vec4(aP, 1.);
}
