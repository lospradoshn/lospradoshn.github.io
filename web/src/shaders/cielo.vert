out vec3 vD;
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2) * 2. - 1.;
  vec2 q = p - uCorre.xy;
  vD = cross(uArr.xyz, uDer.xyz) + uDer.xyz * (q.x * uDer.w) + uArr.xyz * (q.y * uArr.w);
  gl_Position = vec4(p, 1., 1.);
}
