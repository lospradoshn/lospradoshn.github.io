in vec3 vP;
in vec3 vN;
uniform vec4 uArbol;   // árbol grande: xz, radio de hojarasca
uniform vec4 uVista;   // x: acercamiento de la brizna
out vec4 o;

float cubre(float d, float w) { return smoothstep(w, -w, d); }

// Potreros, caña y tierra arada alrededor de la residencial.
vec3 campo(vec2 p, float px) {
  vec2 q = mat2(.956, -.292, .292, .956) * p;
  vec2 tam = vec2(210., 118.);
  q.x += h12(vec2(floor(q.y / tam.y), 3.)) * tam.x;
  vec2 id = floor(q / tam), f = fract(q / tam) * tam;
  float h = h12(id + 11.);
  float borde = min(min(f.x, tam.x - f.x), min(f.y, tam.y - f.y));
  float a = ru(p * .0037).b, b = ru(p * .023 + .4).b, c = ru(p * .19).g;
  vec3 g;
  if (h < .50) {          // caña de azúcar
    g = mix(vec3(.080, .150, .030), vec3(.135, .205, .046), a) * (.72 + .5 * b);
    float s = .5 + .5 * sin(q.x * TAU / 2.6);
    g *= 1. - .30 * s * (1. - smoothstep(.35, 1.3, px));
  } else if (h < .76) {   // potrero
    g = mix(vec3(.085, .140, .034), vec3(.165, .180, .062), b) * (.8 + .35 * c);
  } else if (h < .88) {   // tierra arada
    g = mix(vec3(.170, .115, .070), vec3(.225, .165, .105), b);
    float s = .5 + .5 * sin(q.y * TAU / 1.9);
    g *= 1. - .22 * s * (1. - smoothstep(.3, 1., px));
  } else {                // maíz tierno
    g = mix(vec3(.105, .165, .040), vec3(.150, .150, .070), b * .7);
    float s = smoothstep(.2, .8, .5 + .5 * sin(q.x * TAU / 1.7));
    g = mix(g, vec3(.17, .125, .08), .5 * s * (1. - smoothstep(.3, 1., px)));
  }
  g = mix(vec3(.235, .195, .135) * (.8 + .3 * c), g, smoothstep(1.4, 2.6 + b * 2., borde));
  return g;
}

void main() {
  vec2 p = vP.xz;
  vec3 V = normalize(uOjo.xyz - vP), N = normalize(vN), L = uLuz.xyz;
  float px = max(length(fwidth(p)) * .5, .002);
  vec2 uv = (p - uMapa.xy) * uMapa.z;
  bool fuera = any(lessThan(uv, vec2(.001))) || any(greaterThan(uv, vec2(.999)));
  vec4 A = fuera ? vec4(99., 99., 0., 0.) : texture(uMapaA, uv);
  vec4 B = fuera ? vec4(99., 0., 99., 0.) : texture(uMapaB, uv);
  float n1 = ru(p * .013).b, n2 = ru(p * .061 + .3).b, n3 = ru(p * .37).g, n4 = ru(p * 1.9).r;

  // Césped adentro, campo afuera.
  // El muro corta derecho; afuera de la entrada, el césped se pierde poco a poco.
  float suelta = smoothstep(171., 178., p.y) * step(abs(p.x - 8.), 42.);
  float adentro = smoothstep(.14 + 2. * suelta, -.14 - 2. * suelta, B.b + (n2 - .5) * 6. * suelta);
  vec3 verde = cesped(p, 0.);
  vec3 c = verde;
  if (adentro < 1.) c = mix(campo(p, px), verde, adentro);
  // De cerca, el césped tiene briznas; de lejos, solo color.
  float cerca = 1. - smoothstep(.010, .06, px);
  float hierba = ru(p * 5.3).r * .6 + ru(p * 11.7 + .5).g * .4;
  c *= mix(1., .52 + .96 * hierba, cerca);
  float alto = hierba * .035 * cerca;
  float rug = .95, pav = 0.;

  // Grava y hojarasca bajo el árbol grande, y el remate de grava al final de la calle norte.
  float da = length(p - uArbol.xy);
  float hojas = smoothstep(uArbol.z, uArbol.z * .45, da + (n3 - .5) * 6.) * adentro;
  hojas = max(hojas, smoothstep(5.2, 3.4, length(p - vec2(136.8, -121.0)) + (n3 - .5) * 2.5));
  if (hojas > .003) {
    float pd = ru(p * 2.9).r * .5 + ru(p * 6.7 + .3).g * .5;
    vec3 grava = mix(vec3(.150, .122, .092), vec3(.315, .280, .232), smoothstep(.25, .75, pd));
    grava = mix(grava, vec3(.235, .150, .085), smoothstep(.62, .80, ru(p * .9 + .6).g) * .45);
    c = mix(c, grava * (.82 + .3 * n3), hojas * .88);
    alto = mix(alto, pd * .020 * cerca, hojas);
  }

  // Vías de afuera.
  if (B.r < 3.) {
    bool ruta = p.x > 285. || dot(p - vec2(262., 302.), vec2(.919, .395)) > 0.;
    float m = ruta ? 5.2 : 11.;
    c = mix(c, vec3(.215, .175, .12) * (.8 + .4 * n3), cubre(B.r - 1.6 - n2, .8) * .8);
    vec3 v = ruta ? vec3(.090, .092, .095) * (.8 + .35 * n2) : vec3(.35, .34, .315) * (.86 + .22 * n2);
    float k = cubre(B.r, max(px, .05));
    float raya = cubre(abs(B.r + (ruta ? .35 : .4)) - .07, max(px, .03)) * min(1., .14 / px);
    v = mix(v, vec3(.62), raya * .8);
    if (ruta) v = mix(v, vec3(.62, .42, .06), cubre(abs(B.r + m) - .09, max(px, .03)) * min(1., .18 / px));
    else v = mix(v, vec3(.1, .16, .04) * (.7 + .5 * n3), cubre(-(B.r + m - 1.9), max(px, .05)));
    c = mix(c, v, k);
    pav = k; rug = mix(rug, .75, k);
  }

  // Calles de concreto con juntas, franja verde y acera.
  float w = max(px, .012);
  float enAcera = cubre(A.r - 2.35, w) * cubre(1.05 - A.r, w) * adentro * step(B.r, 1e4);
  float calle = cubre(A.r, w);
  float bord = cubre(A.r - .17, w) * (1. - calle);
  float send = cubre(A.g, w);
  vec2 dir = vec2(cos(A.b), sin(A.b));
  float s = dot(p, dir), t = A.a;
  if (max(max(enAcera, calle), max(bord, send)) > .003) {
    vec3 gris1 = vec3(.420, .398, .352) * (.86 + .18 * n1 + .12 * n2);
    // Calzada
    float medio = abs(t) - A.r;                 // mitad del ancho de esta calle
    vec2 losa = vec2(floor(s / 4.4), t > 0. ? 1. : 0.);
    vec3 v = gris1 * (.93 + .14 * h12(losa + floor(A.b * 40.)));
    float ej = min(abs(fract(s / 4.4) - .5) * -4.4 + 2.2, abs(t));
    if (medio > 5.) ej = min(ej, abs(abs(t) - 3.));
    float junta = cubre(ej - .014, max(px, .010)) * min(1., .030 / px) * step(A.r, -.02);
    float rodada = smoothstep(.75, .0, abs(abs(abs(t) - medio * .5) - .78)) * .10;
    float barrido = ru(vec2(s * 7.1, t * .13)).r;
    v *= (1. - rodada) * mix(1., .93 + .14 * barrido, cerca);
    v *= 1. - .09 * smoothstep(.62, .85, ru(p * .083 + .6).b);     // manchas
    v = mix(v, v * .36, junta * .85);
    v *= mix(1., .80, smoothstep(-.34, -.02, A.r));                 // cuneta
    // Acera
    vec3 ac = vec3(.470, .450, .405) * (.88 + .2 * n2);
    float ja = abs(fract(s / 1.5) - .5) * -1.5 + .75;
    ac *= 1. - .45 * cubre(ja - .008, max(px, .008)) * min(1., .02 / px);
    ac *= .93 + .12 * h12(vec2(floor(s / 1.5), 5.));
    vec3 bo = vec3(.500, .480, .435) * (.9 + .16 * n3) * mix(.62, 1., smoothstep(.0, .05, A.r));
    vec3 se = vec3(.520, .500, .455) * (.88 + .22 * n2);
    c = mix(c, ac, enAcera);
    c = mix(c, bo, bord);
    c = mix(c, se, send);
    c = mix(c, v, calle);
    // Una línea de sombra donde el concreto sube del césped.
    c *= 1. - .35 * cubre(abs(A.g) - .05, max(px, .03)) * min(1., .08 / px) * (1. - calle);
    float k = max(max(enAcera, calle), max(bord, send));
    pav = max(pav, k);
    rug = mix(rug, .82, k);
    alto *= 1. - k;
  }

  // Lluvia: el concreto oscurece y brilla, con charcos donde la losa cede.
  float charco = 0.;
  if (MOJADO > .01) {
    charco = smoothstep(.56, .70, ru(p * .043 + .2).b + .08 * (n3 - .5)) * pav * MOJADO;
    c *= mix(1., mix(.72, .50, pav), MOJADO);
    rug = mix(rug, mix(.55, .22, pav), MOJADO);
  }

  if (cerca > .01) N = relieve(N, vP, alto + pav * n4 * .002 * cerca);
  N = normalize(mix(N, vec3(0., 1., 0.), charco));
  if (charco > .1 && LLUVIA > .05 && px < .03) {
    vec2 g = p * 3.1, id = floor(g), q = h22(id) * .7 + .15;
    float r = length(fract(g) - q), f = fract(TIEMPO * 1.3 + h12(id + 5.));
    N.xz += (fract(g) - q) * sin((r - f * .5) * 60.) * smoothstep(.08, 0., abs(r - f * .5)) * (1. - f) * 2.;
    N = normalize(N);
  }

  float nl = sat(dot(N, L));
  float som = sombra(vP, vec3(0., 1., 0.)) * bajoNube(p);
  float ao = 1. - B.a * .82;
  vec3 luces = uLuzC.rgb * nl * som + ambiente(N) * ao + lamparas(B.g, 0., 1.);
  vec3 r = c * luces;
  // El césped deja pasar algo de luz a contraluz.
  float contra = pow(sat(dot(-V, L)), 3.) * (1. - pav) * .5;
  r += c * uLuzC.rgb * contra * som;
  float f0 = mix(.02, .04, pav), fr = fresnel(N, V, f0);
  r += uLuzC.rgb * ggx(N, V, L, max(rug, .12), f0) * nl * som * mix(.35, 1., pav);
  float refl = pav * max(MOJADO * .55, charco * 1.1) + (1. - pav) * .05;
  if (refl > .01) {
    vec3 q = reflect(-V, N);
    vec3 cc = cieloBase(normalize(vec3(q.x, abs(q.y) + .02, q.z)));
    r = mix(r, r * (1. - fr) + cc * fr * 1.1, refl) ;
    r += vec3(1., .66, .34) * B.g * NOCHE * charco * .35;
  }
  o = vec4(conNiebla(r, vP), 1.);
}
