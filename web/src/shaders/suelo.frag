in vec3 vP;
in vec3 vN;
out vec4 o;

float cubre(float d, float w) { return smoothstep(w, -w, d); }
// Distancia a la línea más cercana de una serie que se repite cada `cada` metros.
float serie(float s, float cada) { return (.5 - abs(fract(s / cada) - .5)) * cada; }

// Un punto visto desde una calle: recorrido, distancia al eje con signo y cuánto se sale de sus puntas.
vec3 enCalle(vec2 p, int f) {
  vec4 c = uD[f];
  vec2 u = c.zw - c.xy, q = p - c.xy;
  float l = length(u), s = dot(q, u / l);
  return vec3(s, (q.y * u.x - q.x * u.y) / l, max(-s, s - l));
}
// Cuánto le falta al punto para la recta en que el concreto de la calle termina; negativo si ya se pasó.
float faltan(vec2 p, int f, float s) {
  vec4 e = uD[s < .5 * length(uD[f].zw - uD[f].xy) ? f + 2 : f + 3];
  // Sin normal, en esa punta no hay otra calle.
  return dot(p - e.xy, e.zw) + 99. * step(dot(e.zw, e.zw), .5);
}

// De qué calle es el concreto en un punto. Devuelve su fila en el plano; en `vecina`, qué tan cerca está el punto de ser
// de otra. Lejos de los cruces basta el mapa; en ellos se decide punto por punto, para que las uniones salgan derechas.
int duena(vec2 p, vec4 A, out float vecina) {
  ivec2 r = ivec2(uD[CALLES].xy);
  int n = r.x + 4 * int(A.b + .5);
  vecina = 9.;
  if (A.a > 3.) return n;
  // Entre la orilla y la esquina redonda manda la calle que llega: su concreto es el que dobla.
  float mejor = 1e5, cede = A.r < .3 ? 5. : 0.;
  for (int i = 0; i < r.y; i++) {
    int f = r.x + i * 4;
    vec3 k = enCalle(p, f);
    vec4 m = uD[f + 1];
    float v = length(vec2(max(k.z, 0.), k.y)) - m.x - m.y * cede;
    if (k.z < 0. && abs(k.y) < m.x) v -= 50.;
    if (faltan(p, f, k.x) < 0.) v += 500.;
    if (v < mejor) { vecina = mejor - v; mejor = v; n = f; } else vecina = min(vecina, v - mejor);
  }
  return n;
}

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

  // Grava y hojarasca bajo el árbol grande, y grava donde se parquea al final de la calle norte.
  float hojas = 0.;
  ivec2 lg = ivec2(uD[GRAVA].xy);
  for (int i = 0; i < lg.y; i++) {
    vec4 g = uD[lg.x + i];
    hojas = max(hojas, smoothstep(g.z, g.z - g.w, length(p - g.xy) + (n3 - .5) * g.w * .7 + (n2 - .5) * 2.));
  }
  // La orilla no se difumina: se riega, piedra por piedra.
  if (hojas > 0. && hojas < 1.) hojas = mix(hojas, smoothstep(.40, .60, hojas + (ru(p * 2.3).r - .5) * .9 + (ru(p * 5.9).g - .5) * .7), .85 * smoothstep(.10, .03, px));
  hojas *= adentro;
  if (hojas > .003) {
    float pd = ru(p * 2.9).r * .5 + ru(p * 6.7 + .3).g * .5;
    vec3 grava = mix(vec3(.150, .122, .092), vec3(.315, .280, .232), smoothstep(.25, .75, pd));
    grava = mix(grava, vec3(.235, .150, .085), smoothstep(.62, .80, ru(p * .9 + .6).g) * .45);
    c = mix(c, grava * (.82 + .3 * n3), hojas * .88);
    alto = mix(alto, pd * .020 * cerca, hojas);
  }

  // Césped sintético entre la plaza y la primera grada.
  if (A.g < 4.5 && A.g > -.1) {
    vec2 g = enGradas(p);
    float k = cubre(g.x - 8.25, .03) * cubre(g.y - .84, .004) * step(4.4, g.x);
    if (k > 0.) { c = mix(c, vec3(.066, .158, .036) * (.66 + .62 * hierba), k); alto = mix(alto, hierba * .012 * cerca, k); hojas *= 1. - k; }
  }

  // Camino de tierra de la salida secundaria al bulevar.
  if (adentro < 1. && p.x < -140. && p.y > 140.) {
    ivec2 l = ivec2(uD[TIERRA].xy);
    float e = 99.;
    for (int i = 0; i < l.y; i++) e = min(e, seg(p, uD[l.x + i * 2].xy, uD[l.x + i * 2].zw) - uD[l.x + i * 2 + 1].x);
    float k = cubre(e + (n3 - .5) * 2.4 + (n2 - .5) * 2., .7) * (1. - adentro);
    vec3 v = mix(vec3(.300, .215, .140), vec3(.380, .290, .195), n2) * (.80 + .36 * n3);
    c = mix(c, v * (1. - .16 * smoothstep(.5, .1, abs(abs(e + 3.4) - .9))), k);
    alto *= 1. - k;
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

  // Senderos de los parques, en losas de un metro ochenta. De cerca se miden punto por punto, para que el borde salga
  // parejo; de lejos basta el mapa. Al llegar a la acera abren un poco hacia los dos lados.
  float w = max(px, .012), hasta = A.r - 2.35;
  vec4 S = A.g < .6 && px < .3 ? senderos(p) : vec4(A.g, .5, 9., 0.);
  float borde = hasta > 0. && S.x < 1.2 ? smin(S.x, hasta, 1.2) : S.x;
  // El césped baja al llegar al concreto: así la orilla no brinca.
  alto *= smoothstep(0., .08, min(borde, A.r < 1.05 ? min(A.r - .26, 1.05 - A.r) : hasta));
  float send = cubre(borde, w) * smoothstep(1.4, 1.6, A.r) * adentro;
  if (send > .003) {
    vec3 v = vec3(.490, .470, .424) * (.87 + .21 * n2) * (.94 + .10 * h12(vec2(floor(S.y), S.w)));
    v *= mix(1., .93 + .14 * hierba, cerca);
    v *= 1. - .08 * smoothstep(.60, .85, ru(p * .11 + .2).b);     // manchas
    // Juntas: entre losas, donde el sendero topa con un anillo o con la plaza, y donde empieza la acera.
    float fina = max(px, .009), j = cubre(serie(S.y * 1.8, 1.8) - .008, fina);
    if (S.w < 20.) j *= smoothstep(.2, .3, min(S.z, abs(hasta)));   // la primera y la última son las de abajo
    j = max(j, cubre(S.z - .009, fina) * smoothstep(0., -.3, S.x));
    j = max(j, cubre(abs(hasta) - .009, fina));
    c = mix(c, v * (1. - .5 * j * min(1., .022 / px)), send);
    pav = max(pav, send);
    rug = mix(rug, .82, send);
    alto *= 1. - send;
  }
  // Una línea de sombra donde el concreto sube del césped.
  c *= 1. - .35 * cubre(abs(borde) - .05, max(px, .03)) * min(1., .08 / px) * smoothstep(.05, .6, hasta);

  // Calles de concreto con juntas, bordillo, franja verde y acera.
  float enAcera = cubre(hasta, w) * cubre(1.05 - A.r, w) * adentro;
  float calle = cubre(A.r, w);
  float bord = cubre(A.r - .26, w) * adentro;
  if (max(max(enAcera, calle), bord) > .003) {
    float vecina;
    int f = duena(p, A, vecina);
    vec3 k0 = enCalle(p, f);
    vec4 m = uD[f + 1];
    float s = k0.x, t = k0.y, junto = faltan(p, f, s);
    // Donde la calle se corta derecho no hay bordillo ni acera que le den la vuelta.
    float fin = s - m.z;
    calle *= cubre(fin, w); bord *= cubre(fin + .02, w); enAcera *= cubre(fin + .7, w);

    vec3 gris1 = vec3(.420, .398, .352) * (.86 + .18 * n1 + .12 * n2);
    // Calzada: losas de dos metros y medio a cada lado del eje. En los cruces, la calle que sigue de largo lleva su
    // orilla marcada y la que llega empieza ahí.
    const float LARGO = 2.45;
    vec3 v = gris1 * (.93 + .14 * h12(vec2(floor(s / LARGO), t > 0. ? 1. : 0.) + float(f) * 7.3));
    float ej = min(mix(9., serie(s, LARGO), smoothstep(.45, .5, junto)), abs(t));
    if (m.x > 5.) ej = min(ej, abs(abs(t) - 3.));
    ej = min(ej, abs(junto));
    if (A.r < -.10 && m.y < 1.9 && (m.y < .5 || k0.z < -9.)) ej = min(ej, abs(m.x - abs(t)));
    float junta = cubre(ej - .013, max(px, .010)) * min(1., .028 / px) * smoothstep(-.02, -.06, A.r);
    float rodada = smoothstep(.75, .0, abs(abs(abs(t) - m.x * .5) - .78)) * .10 * step(2., A.a);
    float barrido = ru(vec2(s * 7.1, t * .13)).r;
    v *= (1. - rodada) * mix(1., .93 + .14 * barrido, cerca);
    v *= 1. - .09 * smoothstep(.62, .85, ru(p * .083 + .6).b);     // manchas
    v = mix(v, v * .36, junta * .85);
    v *= mix(1., .80, smoothstep(-.34, -.02, A.r));                 // cuneta
    // Piedritas sueltas donde el concreto topa con la grava.
    if (fin > -5.) v = mix(v, vec3(.20, .18, .155), step(.66, ru(p * 3.7).r) * smoothstep(-4., .3, fin + (n2 - .5) * 4.) * smoothstep(.05, .012, px) * .8);
    // Acera
    vec3 ac = vec3(.470, .450, .405) * (.88 + .2 * n2);
    float ja = min(serie(s, 1.5), vecina * .7);
    ac *= 1. - .45 * cubre(ja - .008, max(px, .008)) * min(1., .02 / px);
    ac *= .93 + .12 * h12(vec2(floor(s / 1.5), float(f)));
    // Bordillo: baja hacia la calle, con una junta cada metro.
    vec3 bo = vec3(.500, .480, .435) * (.9 + .16 * n3) * mix(.60, 1., smoothstep(.0, .04, A.r)) * mix(.88, 1.06, smoothstep(.06, .22, A.r));
    bo *= 1. - .35 * cubre(serie(s, 1.) - .006, max(px, .006)) * min(1., .015 / px) * step(3., A.a);
    c = mix(c, ac, enAcera);
    c = mix(c, bo, bord);
    c = mix(c, v, calle);
    float k = max(max(enAcera, calle), bord);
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
