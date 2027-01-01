in vec3 vP;
in vec3 vN;
in vec4 vC;
in vec2 vUV;
flat in uvec4 vM;
flat in vec3 vT;
uniform sampler2D uRotulo;
uniform sampler2D uLetreros;
out vec4 o;

void main() {
  vec3 N = normalize(vN), V = normalize(uOjo.xyz - vP), L = uLuz.xyz;
  if (!gl_FrontFacing) N = -N;
  vec3 c = lin(vC.rgb);
  float rug = max(vC.a, .02), luz = float(vM.z) / 255., ao = float(vM.w) / 255.;
  float f0 = .035, refl = 0., pasa = 0.;
  vec3 emite = vec3(0.);
  uint m = vM.x;
  if (m != 11u) rug = max(rug, .04);
  float px = max(length(fwidth(vUV)), 1e-4);
  vec2 uv = vUV;
  vec3 g = ru(uv * .173 + vP.xz * .013).rgb;

  if (m == 1u) {                       // teja de barro
    vec2 t = vec2(uv.x / .23, uv.y / .36);
    float fila = floor(t.y);
    t.x += mod(fila, 2.) * .5;
    vec2 id = vec2(floor(t.x), fila), f = fract(t);
    float cerca = 1. - smoothstep(.05, .16, px);
    c *= mix(1., .78 + .44 * h12(id + 3.), .35 + .65 * cerca) * (.90 + .2 * g.b);
    float lomo = sqrt(max(1. - pow(f.x * 2. - 1., 2.), 0.));
    N = mix(N, relieve(N, vP, (lomo * .055 + (1. - f.y) * .045)), cerca);
    c *= mix(1., smoothstep(0., .16, f.y) * .45 + .55, cerca) * mix(1., .62 + .38 * lomo, cerca * .7);
  } else if (m == 2u) {                // lámina engargolada
    float f = abs(fract(uv.x / .46) - .5) * .46, w = max(.018, px * .7);
    float s = smoothstep(w, 0., f) * min(1., .03 / px);
    c *= 1. - .28 * s;
    c *= .94 + .12 * g.b;
    f0 = .10; refl = .35;
  } else if (m == 3u) {                // vidrio
    vec3 r = reflect(-V, N);
    float fr = fresnel(N, V, .07);
    vec3 cielo = cieloBase(normalize(vec3(r.x, abs(r.y) + .03, r.z)));
    float nube = smoothstep(.45, .75, ru(r.xz / (abs(r.y) + .4) * .22 + .3).b) * (1. - NOCHE);
    cielo = mix(cielo, uCielo.rgb * 1.7, nube * .55);
    vec3 dentro = c * luz * (NOCHE * 2.7 + .02) * (.72 + .4 * g.r);
    vec3 base = vec3(.012, .017, .019) * (ambiente(N) * 1.4 + .02);
    o = vec4(conNiebla(base + dentro + cielo * fr * 1.5 + uLuzC.rgb * ggx(N, V, L, .09, .06) * .5, vP), 1.);
    return;
  } else if (m == 4u) {                // tabla
    float f = fract(uv.y / .13), w = max(.05, px / .13);
    c *= .82 + .36 * ru(vec2(uv.x * .11, floor(uv.y / .13) * .27)).g;
    c *= 1. - .55 * smoothstep(w, 0., min(f, 1. - f)) * min(1., .05 / px);
    c *= .9 + .2 * ru(vec2(uv.x * .35, uv.y * 3.1)).r;
  } else if (m == 5u) {                // concreto
    c *= .84 + .22 * g.b + .12 * ru(uv * .9).r;
  } else if (m == 6u) {                // corteza
    float a = ru(vec2(uv.x * .42, uv.y * .085)).b, b = ru(vec2(uv.x * 1.3, uv.y * .21) + .3).g;
    float s = a * .7 + b * .3;
    c *= .52 + .86 * s;
    c = mix(c, c * vec3(.86, 1.02, .78), smoothstep(.55, .75, g.g) * .4);
    N = relieve(N, vP, s * .10);
  } else if (m == 7u) {                // metal pintado
    c *= vT;
    f0 = .06; refl = .8;
  } else if (m == 9u) {                // bloque
    vec2 t = vec2(uv.x / .4, uv.y / .2);
    t.x += mod(floor(t.y), 2.) * .5;
    vec2 f = abs(fract(t) - .5) * vec2(.4, .2), w = vec2(.2, .1) - f;
    float junta = smoothstep(max(.012, px), 0., min(w.x, w.y)) * min(1., .03 / px);
    c *= (.86 + .24 * h12(floor(t))) * (1. - .30 * junta);
    // Escurrimientos de lluvia desde el remate.
    c *= 1. - .26 * smoothstep(.46, .78, ru(vec2(uv.x * .31, uv.y * .021)).b);
  } else if (m == 20u) {               // ladrillo
    vec2 t = vec2(uv.x / .24, uv.y / .078);
    t.x += mod(floor(t.y), 2.) * .5;
    vec2 f = abs(fract(t) - .5) * vec2(.24, .078), w = vec2(.12, .039) - f;
    float junta = smoothstep(max(.006, px), 0., min(w.x, w.y)) * min(1., .012 / px);
    c = mix(c * (.80 + .36 * h12(floor(t))), vec3(.33, .30, .26), junta * .55);
  } else if (m == 16u) {               // letrero: fondo de la pieza y letras de la textura
    float a = texture(uLetreros, uv).r, w = max(fwidth(a) * .9, .05);
    c = mix(c, luz > .5 ? vec3(.86) : vec3(.020, .026, .034), smoothstep(.5 - w, .5 + w, a));
  } else if (m == 19u) {               // césped de las jardineras
    c *= .62 + .55 * ru(vP.xz * 2.3).r + .25 * ru(vP.xz * 6.1 + .4).g;
    pasa = .25;
  } else if (m == 10u) {               // seto
    float a = ru(vP.xz * 1.3 + vP.y * .9).r, b = ru(vP.zy * 2.9 + vP.x).g;
    float s = a * .55 + b * .45;
    c *= .50 + .95 * s;
    N = normalize(N + (vec3(a, b, fract(a * 7.3)) - .5) * 1.1);
    pasa = .35;
  } else if (m == 11u) {               // pelo de Praditos
    if (rug < .3) {                    // ojos: húmedos y con brillo propio
      vec3 q = reflect(-V, N);
      float fr = fresnel(N, V, .05);
      if (rug > .042 && luz < .5) {
        float a = vUV.x, w = max(fwidth(a), .012);
        vec3 iris = mix(vec3(.085, .030, .010), vec3(.36, .150, .042), smoothstep(.25, -.75, vUV.y + .2));
        iris *= .8 + .35 * ru(vec2(vP.x * 9., a * .3)).r;
        c = mix(c, vec3(.030, .013, .008), smoothstep(.74 + w, .74 - w, a));
        c = mix(c, iris, smoothstep(.68 + w, .68 - w, a));
        c = mix(c, vec3(.006), smoothstep(.41 + w, .41 - w, a));
      }
      o = vec4(conNiebla(c * (uLuzC.rgb * .30 * sat(dot(N, L) * .6 + .5) + ambiente(N) * .9 + luz * .35 + .04) + cieloBase(normalize(vec3(q.x, abs(q.y), q.z))) * fr * .5 + uLuzC.rgb * ggx(N, V, L, .12, .05) * .6, vP), 1.);
      return;
    }
    float a = ru(vec2(vP.x * 5.1 + vP.z * 4.3, vP.y * 1.9)).r, b = ru(vec2(vP.z * 11. - vP.x * 9., vP.y * 4.3)).g;
    c *= .82 + .22 * a + .16 * b;
    N = normalize(N + (vec3(a, b, fract(a * 5.7)) - .5) * .34);
    pasa = .45;
    // De noche, una luz tenue propia para que Praditos no se pierda. Borde encendido, como el pelo a contraluz.
    emite = c * vec3(.105, .088, .066) * NOCHE * (.6 + .4 * N.y) + c * (uCielo.rgb * .55 + uLuzC.rgb * .22 * sat(dot(-V, L) * .5 + .6)) * pow(1. - sat(dot(N, V)), 3.);
  } else if (m == 12u) {               // luminaria
    o = vec4(conNiebla(c * luz * (NOCHE * 7.5 + .5), vP), 1.);
    return;
  } else if (m == 13u) {               // tierra
    c *= .7 + .6 * ru(uv * .6).r;
  } else if (m == 14u) {               // letras del rótulo
    float a = texture(uRotulo, uv).r;
    a = sat((a - .5) / max(fwidth(a) * 1.3, .02) + .5);
    emite = c * a * NOCHE * luz * 1.9;
    c = mix(vec3(.0070, .0109, .0194), c, a);
    rug = mix(.32, .45, a);
  } else if (m == 15u) {               // piedra o porcelanato
    vec2 t = vec2(uv.x / .62, uv.y / .31), f = abs(fract(t) - .5) * vec2(.62, .31), w = vec2(.31, .155) - f;
    float junta = smoothstep(max(.007, px), 0., min(w.x, w.y)) * min(1., .02 / px);
    c *= (.88 + .2 * h12(floor(t) + 7.)) * (1. - .35 * junta) * (.92 + .16 * g.b);
  } else if (m == 0u) {                // repello pintado
    c *= .94 + .09 * g.b;
    // Escurrimientos apenas visibles bajo los bordes.
    c *= 1. - .05 * smoothstep(.45, .8, ru(vec2(uv.x * .7, uv.y * .04)).b);
  }

  float moja = MOJADO * sat(N.y * 1.3);
  c *= 1. - .38 * moja;
  rug = mix(rug, .18, moja * .8);

  vec4 B = mapaB(vP.xz);
  ao *= 1. - B.a * exp(-max(vP.y, 0.) * .55) * .75;
  float nl = dot(N, L);
  float s = nl > -.3 ? sombra(vP, normalize(vN)) * bajoNube(vP.xz) : 0.;
  float d = pasa > 0. ? sat((nl + pasa) / (1. + pasa)) : sat(nl);
  vec3 luces = uLuzC.rgb * d * s + ambiente(N) * ao + lamparas(B.g, vP.y, .45 + .35 * abs(N.y));
  vec3 r = c * luces + uLuzC.rgb * ggx(N, V, L, rug, f0) * sat(nl) * s;
  refl = max(refl, moja * .9);
  if (refl > 0.) {
    vec3 q = reflect(-V, N);
    r += cieloBase(normalize(vec3(q.x, abs(q.y) + .02, q.z))) * fresnel(N, V, f0) * refl * ao * (1. - rug * .6);
  }
  o = vec4(conNiebla(r + emite, vP), 1.);
}
