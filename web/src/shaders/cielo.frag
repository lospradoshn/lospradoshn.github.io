in vec3 vD;
out vec4 o;

float nube(vec2 p) {
  // Se retuerce un poco para que no parezca ruido plano.
  vec2 w = vec2(ru(p * 1.7 + .13).b, ru(p * 1.7 + .57).b) - .5;
  p += w * .055;
  float a = ru(p).b, b = ru(p * 2.63 + .37).b, c = ru(p * 6.9 + .11).b, d = ru(p * 15.7 + .73).b;
  return a * .52 + b * .27 + c * .14 + d * .07;
}

void main() {
  vec3 d = normalize(vD), gx = dFdx(d), gy = dFdy(d);
  vec3 c = cieloBase(d);
  float m = max(dot(d, uAstro.xyz), 0.), cub = uCenit.w;
  float claro = 1. - smoothstep(.55, 1., cub);

  if (NOCHE > .02 && d.y > 0.) {
    // Estrellas en una rejilla sobre la esfera.
    vec3 g = d * 170., id = floor(g), q = fract(g) - .5;
    float h = h13(id);
    float s = smoothstep(.985, 1., h) * smoothstep(.42, .0, length(q));
    s *= .65 + .35 * sin(TIEMPO * (1.5 + h * 4.) + h * 90.);
    vec3 tono = mix(vec3(.75, .85, 1.2), vec3(1.2, .95, .75), fract(h * 517.));
    // Una franja más clara para la Vía Láctea.
    float via = pow(sat(1. - abs(dot(d, normalize(vec3(.62, -.38, .68))))), 9.) * ru(d.xz * .9 + d.y).b;
    c += (tono * s * 1.6 + vec3(.030, .034, .052) * via) * NOCHE * claro * smoothstep(0., .22, d.y);
  }
  // Luna con su fase real.
  {
    const float R = .021;
    vec3 L = uLuna.xyz;
    vec3 X = normalize(cross(vec3(0., 1., 0.), L)), Y = cross(L, X);
    vec2 q = vec2(dot(d, X), dot(d, Y)) / R;
    float r2 = dot(q, q);
    if (r2 < 1.4 && dot(d, L) > 0.) {
      float a = uLuna.w * TAU;
      // El lado iluminado mira hacia el sol.
      vec2 s2 = vec2(dot(uAstro.w > .5 ? uAstro.xyz : -X, X), dot(uAstro.w > .5 ? uAstro.xyz : -Y * .4, Y));
      s2 = length(s2) > .01 ? normalize(s2) : vec2(1., 0.);
      vec3 n = vec3(q, sqrt(max(1. - r2, 0.)));
      float lit = smoothstep(-.06, .22, dot(n, vec3(s2 * abs(sin(a)), -cos(a))));
      float mar = .72 + .5 * ru(q * .13 + .4).b;
      vec3 k = vec3(1.02, .98, .90) * mar * (lit + .015) * mix(.45, 2.6, NOCHE);
      c = mix(c, max(c, k), smoothstep(1.06, .94, sqrt(r2)) * smoothstep(-.02, .03, d.y) * mix(.12, 1., claro) * (lit * .97 + .03));
    }
    c += uHalo.rgb * (1. - uAstro.w) * pow(max(dot(d, L), 0.), 260.) * .5;
  }
  // Sol
  if (uAstro.w > .5) c += uHalo.rgb * (smoothstep(.99992, .99998, m) * 14. + pow(m, 900.) * .9 + pow(m, 9000.) * 3.) * mix(1., .04, smoothstep(.5, .95, cub)) * smoothstep(-.012, .012, d.y);

  // Cúmulos: una capa plana con luz propia, y un banco sobre el horizonte.
  if (cub > .02 && d.y > .004) {
    vec3 luz = uLuzC.rgb * (.30 + .36 * uAstro.w) + uCielo.rgb * .95;
    vec3 som = uCielo.rgb * .80 + uHoriz.rgb * .22;
    float brillo = pow(m, 9.) * (1. - NOCHE * .7);
    vec2 p = d.xz * (1.25 / (d.y + .13)) * .115 + uViento.xy * uViento.w * .00006;
    float n = nube(p), u = mix(.70, .27, cub);
    float den = smoothstep(u, u + mix(.17, .34, cub), n);
    float hacia = nube(p + normalize(uAstro.xz + .001) * .012 * (1.2 - sat(uAstro.y)));
    float espesor = smoothstep(u, u + .42, hacia);
    vec3 k = mix(luz, som, sat(espesor * 1.05 + den * .12));
    k += uHalo.rgb * brillo * (1. - den) * 1.4;
    k = mix(k, som * mix(.86, .55, LLUVIA), smoothstep(.72, 1., cub) * .75);
    float a = den * smoothstep(.015, .15, d.y) * mix(.92, 1., cub);
    c = mix(c, k, a);

    // El banco se enrolla en todo el horizonte. Para que no quede costura donde el ángulo da la vuelta, el dibujo se
    // repite un número entero de veces y el tamaño de cada punto se saca de la dirección, no del ángulo.
    float az = atan(d.z, d.x) / TAU, h = d.y, r2 = dot(d.xz, d.xz) * TAU;
    vec2 q = vec2(az * 9. + uViento.w * .000012, h * 1.35);
    vec2 ax = vec2((d.x * gx.z - d.z * gx.x) / r2 * 9., gx.y * 1.35), ay = vec2((d.x * gy.z - d.z * gy.x) / r2 * 9., gy.y * 1.35);
    const vec2 f1 = vec2(24. / 9., 2.1), f2 = vec2(55. / 9., 6.1);
    float b = textureGrad(uRuido, q, ax, ay).b * .60 + textureGrad(uRuido, q * f1 + .2, ax * f1, ay * f1).b * .28 + textureGrad(uRuido, q * f2 + .6, ax * f2, ay * f2).b * .14;
    float alto = .055 + .15 * textureGrad(uRuido, vec2(az * 3., .21), vec2(ax.x / 3., 0.), vec2(ay.x / 3., 0.)).b;
    float dn = smoothstep(.0, .075, b - .30 - h / alto * .30 + (cub - .35) * .16) * smoothstep(.004, .022, h);
    float arriba = sat((b - .42) * 2.6 + h / alto * .55);
    vec3 kb = mix(som, luz * 1.02, arriba * (.45 + .55 * sat(dot(normalize(d.xz), -normalize(uAstro.xz + .001)) * .5 + .6)));
    kb = mix(kb, uHoriz.rgb, .34);
    c = mix(c, kb, dn * .88 * smoothstep(.04, .3, cub) * (1. - .5 * smoothstep(.75, 1., cub)));
  }
  // El horizonte siempre se funde con la neblina.
  c = mix(c, cieloBase(vec3(d.x, .012, d.z)), smoothstep(.030, -.004, d.y));
  o = vec4(c, 1.);
}
