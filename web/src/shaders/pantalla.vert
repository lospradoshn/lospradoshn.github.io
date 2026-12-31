out vec2 vQ;
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  vQ = p;
  gl_Position = vec4(p * 2. - 1., 1., 1.);
}
