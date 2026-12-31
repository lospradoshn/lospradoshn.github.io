in vec3 vP;
in vec3 vN;
in vec4 vC;
out vec4 o;
float quebrada(vec2 p) {
  float a = 1. - abs(ru(p * .0011 + .2).b * 2. - 1.), b = 1. - abs(ru(p * .0031 + .7).b * 2. - 1.);
  return a * 85. + b * 34. + ru(p * .0097).b * 16.;
}
void main() {
  vec3 N = normalize(vN), L = uLuz.xyz;
  float a = ru(vP.xz * .00042).b, b = ru(vP.xz * .0021 + .3).b, d = ru(vP.xz * .009).g, e = ru(vP.xz * .031 + vP.y * .02).r;
  vec3 c = mix(vec3(.022, .050, .018), vec3(.052, .082, .028), b) * (.62 + .7 * d) * (.78 + .44 * e);
  c = mix(c, vec3(.115, .118, .052), smoothstep(.50, .72, a) * smoothstep(650., 120., vP.y) * .75);
  // Quebradas y copas: relieve que la malla no alcanza a tener.
  float h0 = quebrada(vP.xz), hx = quebrada(vP.xz + vec2(9., 0.)), hz = quebrada(vP.xz + vec2(0., 9.));
  N = normalize(N - vec3(hx - h0, 0., hz - h0) / 9. * .85);
  c *= .62 + h0 * .0042;
  float nl = sat(dot(N, L));
  vec3 r = c * (uLuzC.rgb * nl * bajoNube(vP.xz * .55) + ambiente(N) * (.55 + .45 * vC.a));
  r = conNiebla(r, vP);
  // Jirones de nube enredados en las cumbres.
  float cub = uCenit.w;
  float alto = 900. - 420. * cub;
  float n = ru(vP.xz * .00023 + vec2(vP.y * .0005, 0.) + uViento.xy * uViento.w * .000012).b * .65 + ru(vP.xz * .0011 + vP.y * .0014).b * .35;
  float k = smoothstep(alto - 260., alto + 260., vP.y + (n - .45) * 900.) * smoothstep(.12, .5, cub);
  vec3 nube = uLuzC.rgb * .28 + uCielo.rgb * 1.0;
  o = vec4(mix(r, mix(nube, uHoriz.rgb, .35), k * .86), 1.);
}
