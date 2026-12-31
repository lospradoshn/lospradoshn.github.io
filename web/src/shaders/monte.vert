layout(location = 0) in vec3 aP;
layout(location = 1) in vec4 aN;
layout(location = 2) in vec4 aC;
uniform mat4 uProy;
out vec3 vP;
out vec3 vN;
out vec4 vC;
void main() { vP = aP; vN = aN.xyz; vC = aC; gl_Position = uProy * vec4(aP, 1.); }
