// Iluminación compartida por los sombreadores de superficie.
uniform sampler2DArrayShadow uSombra;
uniform sampler2D uMapaA;  // distancia a calle, a sendero, rumbo de la calle, distancia al eje
uniform sampler2D uMapaB;  // distancia a vías, luz de lámparas, distancia al contorno, sombra de contacto

// Filtro de 5 × 5 con nueve lecturas (Castaño).
float pcf(vec3 s, float capa) {
  vec2 tam = vec2(textureSize(uSombra, 0).xy), t = 1. / tam;
  vec2 uv = s.xy * tam, b = floor(uv + .5);
  float a = uv.x + .5 - b.x, c = uv.y + .5 - b.y;
  b = (b - .5) * t;
  vec3 uw = vec3(4. - 3. * a, 7., 1. + 3. * a), vw = vec3(4. - 3. * c, 7., 1. + 3. * c);
  vec3 u = vec3((3. - 2. * a) / uw.x - 2., (3. + a) / uw.y, a / uw.z + 2.) * t.x;
  vec3 v = vec3((3. - 2. * c) / vw.x - 2., (3. + c) / vw.y, c / vw.z + 2.) * t.y;
  float r = 0.;
  for (int i = 0; i < 3; i++) for (int j = 0; j < 3; j++)
    r += uw[i] * vw[j] * texture(uSombra, vec4(b + vec2(u[i], v[j]), capa, s.z));
  return r / 144.;
}

float sombra(vec3 p, vec3 n) {
  float oblicuo = 1. - sat(dot(n, uLuz.xyz));
  vec3 q = p + n * uMapa.w * (1.1 + 3.4 * oblicuo);
  vec3 a = (uS0 * vec4(q, 1.)).xyz;
  float borde = max(abs(a.x), abs(a.y));
  float r = 1.;
  if (borde < .97) r = pcf(a * .5 + .5, 0.);
  if (borde > .88) {
    vec3 b = (uS1 * vec4(p + n * uMapa.w * 4. * (.7 + 2.2 * oblicuo), 1.)).xyz;
    float e = max(abs(b.x), abs(b.y));
    float l = e < .98 ? mix(pcf(b * .5 + .5, 1.), 1., smoothstep(.86, .98, e)) : 1.;
    r = mix(r, l, smoothstep(.88, .97, borde));
  }
  return mix(1., r, uLuz.w);
}

// Sombra económica para lo que se ilumina por vértices (hojas y césped).
float sombraV(vec3 p) {
  vec3 a = (uS0 * vec4(p + uLuz.xyz * uMapa.w * 2.5, 1.)).xyz;
  float capa = 0.;
  if (max(abs(a.x), abs(a.y)) > .97) {
    a = (uS1 * vec4(p + uLuz.xyz * uMapa.w * 8., 1.)).xyz;
    capa = 1.;
    if (max(abs(a.x), abs(a.y)) > .98) return 1.;
  }
  vec3 s = a * .5 + .5;
  float t = 1.4 / float(textureSize(uSombra, 0).x);
  float r = texture(uSombra, vec4(s.xy + vec2(-t, -t), capa, s.z)) + texture(uSombra, vec4(s.xy + vec2(t, -t), capa, s.z))
          + texture(uSombra, vec4(s.xy + vec2(-t, t), capa, s.z)) + texture(uSombra, vec4(s.xy + vec2(t, t), capa, s.z));
  return mix(1., r * .25, uLuz.w);
}

vec3 ambiente(vec3 n) {
  float t = n.y * .5 + .5;
  vec3 c = mix(uSuelo.rgb, uCielo.rgb, t * t * (3. - 2. * t));
  // El lado del sol recibe algo más de claridad del horizonte.
  return c + uHSol.rgb * .10 * uAstro.w * sat(dot(n, normalize(vec3(uAstro.x, .25, uAstro.z)))) * (1. - uCenit.w * .7);
}

vec4 mapaB(vec2 p) {
  vec2 uv = (p - uMapa.xy) * uMapa.z;
  return (any(lessThan(uv, vec2(0.))) || any(greaterThan(uv, vec2(1.)))) ? vec4(99., 0., 99., 0.) : texture(uMapaB, uv);
}

// Luz de los postes: un charco claro en el suelo que se apaga hacia arriba. Las lámparas de la residencial son blancas.
vec3 lamparas(float l, float alto, float nl) {
  return vec3(1., .86, .66) * l * NOCHE * exp(-max(alto - 1.6, 0.) * .62) * nl * 1.15;
}

// Los bombillos colgados del árbol grande: de noche encienden el tronco y las hojas de abajo.
vec3 bombillos(vec3 p) {
  vec2 q = p.xz - GRANDE;
  return vec3(1., .70, .36) * NOCHE * smoothstep(13., 3., length(q)) * smoothstep(12.5, 5.5, p.y) * smoothstep(-.5, 3.5, p.y);
}

float ggx(vec3 n, vec3 v, vec3 l, float rug, float f0) {
  vec3 h = normalize(v + l);
  float a = rug * rug, a2 = a * a;
  float nh = sat(dot(n, h)), nl = sat(dot(n, l)), nv = max(dot(n, v), .05), lh = sat(dot(l, h));
  float d = nh * nh * (a2 - 1.) + 1.;
  float k = (rug + 1.) * (rug + 1.) * .125;
  float g = (nl / (nl * (1. - k) + k)) * (1. / (nv * (1. - k) + k));
  return min(a2 / (3.1416 * d * d) * g * (f0 + (1. - f0) * pow(1. - lh, 5.)) * .785, 3.);
}

float fresnel(vec3 n, vec3 v, float f0) { return f0 + (1. - f0) * pow(1. - sat(dot(n, v)), 5.); }

#ifndef VERTICE
// Relieve a partir de una altura en la pantalla (Mikkelsen).
vec3 relieve(vec3 n, vec3 p, float h) {
  vec3 dx = dFdx(p), dy = dFdy(p), r1 = cross(dy, n), r2 = cross(n, dx);
  float det = dot(dx, r1);
  vec3 g = sign(det) * (dFdx(h) * r1 + dFdy(h) * r2);
  return normalize(abs(det) * n - g);
}
#endif
