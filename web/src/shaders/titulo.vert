// El rótulo flota en el paisaje, detrás del árbol, justo donde la página reserva su lugar.
uniform vec4 uRect;    // esquinas en pantalla: x0, y0, x1, y1 (de −1 a 1)
uniform vec2 uLejos;   // distancia y opacidad
out vec2 vUV;
void main() {
  int k = gl_VertexID;
  vec2 u = vec2(k % 2 == 0 ? 0. : 1., k < 2 ? 0. : 1.);
  vUV = vec2(u.x, u.y * .797);
  vec2 q = mix(uRect.xy, uRect.zw, u) - uCorre.xy;
  vec3 p = uOjo.xyz + (cross(uArr.xyz, uDer.xyz) + uDer.xyz * (q.x * uDer.w) + uArr.xyz * (q.y * uArr.w)) * uLejos.x;
  gl_Position = uVP * vec4(p, 1.);
}
