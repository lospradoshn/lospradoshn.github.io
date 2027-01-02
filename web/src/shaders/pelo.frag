in vec3 vP;
in vec3 vN;
in vec3 vL;
in vec3 vNL;
in vec3 vT;
in vec4 vC;
in vec2 vUV;
in float vLargo;
in float vSol;
in vec4 vNie;
in vec2 vPiso;
flat in uvec4 vM;
flat in float vCapa;
uniform vec4 uPelo;   // x: cuántas capas hay (0 a 1); y: 1 si el borde se suaviza con las muestras
out vec4 o;

// Ojos: húmedos, con iris ámbar y sombra de la gorra.
vec3 ojo(vec3 N, vec3 V, vec3 L, vec3 c, float luz) {
  vec3 q = reflect(-V, N);
  float fr = fresnel(N, V, .05);
  if (luz < .5 && vC.a > .042) {
    float a = vUV.x, w = max(fwidth(a), .012);
    vec3 iris = mix(vec3(.30, .105, .018), vec3(.78, .36, .065), smoothstep(.55, -.75, vUV.y));
    iris *= .82 + .36 * ru(vec2(atan(vL.x, vL.y) * 2.1, a * .22)).r;
    iris *= mix(1., .55, smoothstep(.62, .84, a));
    c = mix(c, vec3(.055, .020, .008), smoothstep(.90 + w, .90 - w, a));
    c = mix(c, iris, smoothstep(.83 + w, .83 - w, a));
    c = mix(c, vec3(.005), smoothstep(.50 + w, .50 - w, a));
    c *= mix(.52, 1., smoothstep(.95, .35, vUV.y));
  }
  return c * (uLuzC.rgb * .30 * sat(dot(N, L) * .6 + .5) * mix(.5, 1., vSol) + ambiente(N) * 1.1 + luz * .35 + .04)
       + cieloBase(normalize(vec3(q.x, abs(q.y), q.z))) * fr * .5 + uLuzC.rgb * ggx(N, V, L, .12, .05) * .6 * vSol;
}

void main() {
  vec3 N = normalize(vN), V = normalize(uOjo.xyz - vP), L = uLuz.xyz;
  if (!gl_FrontFacing) N = -N;
  vec3 c = lin(vC.rgb);
  float rug = vC.a, luz = float(vM.z) / 255., ao = float(vM.w) / 255.;
  if (rug < .3) {
    o = vec4(ojo(N, V, L, c, luz) * vNie.a + vNie.rgb, 1.);
    return;
  }
  float a = 1., brillo = 0., pasa = .18, f0 = .035;
  vec3 borde = vec3(0.);
  float pelo = sat(vLargo / .010);
  if (pelo > 0.) {
    // Cada celda de la piel tiene un pelo, con su propio largo y tono. De la piel a la punta se adelgaza.
    // La rejilla va girada y torcida para que no se note en las partes planas.
    const mat3 R = mat3(.36, .48, -.80, -.80, .60, 0., .48, .64, .60);
    vec3 t0 = ru(vL.xy * 3.7 + vL.z * 2.9).rgb - .5;
    vec3 q = R * vL / .0078 + t0 * 2.2, id = floor(q), nl = R * normalize(vNL);
    float h = h13(id + 7.), e = h13(id + 31.);
    vec3 f = fract(q) - .5 + (vec3(h, e, fract(h * 7. + e)) - .5) * .7;
    f -= nl * dot(f, nl);
    float px = length(fwidth(vL)) / .0078 * .7;
    if (vCapa > 0.) {
      float t = vCapa / (.48 + .52 * h);
      if (t >= 1. || vLargo < .002) discard;
      float r = .62 * pow(1. - t, .5);
      // De lejos las celdas miden menos que un punto: queda lo que cubren en promedio.
      a = mix(sat((r - length(f)) / max(px, .10) + .5), sat(r * r * 2.4), smoothstep(.55, 1.3, px));
      if (uPelo.y > .5 ? a < .04 : a < .5) discard;
    }
    // Mechones anchos a lo largo del peinado, y la raíz más oscura que la punta.
    float m = ru(vec2(vL.x * 2.3 + vL.z * 1.9, vL.y * .55)).r, n = ru(vec2(vL.z * 5.3 - vL.x * 4.1, vL.y * 1.3)).g;
    float raiz = mix(1., .44, uPelo.x * pelo);
    c *= mix(raiz, 1.16, pow(vCapa, .65)) * (.86 + .28 * mix(e, .5, smoothstep(.5, 1.2, px))) * (.80 + .24 * m + .16 * n);
    N = normalize(N + (vec3(m, n, e) - .5) * .30 * pelo);
    pasa = .45;
    // Brillo a lo largo del pelo, no en un punto.
    float th = dot(normalize(vT), normalize(L + V));
    brillo = pow(sqrt(max(1. - th * th, 0.)), 34.) * .10 * mix(.5, vCapa, uPelo.x) * pelo;
  } else if (rug > .8) {
    // Tela: un tejido apenas visible.
    c *= .88 + .24 * ru(vec2(vL.x * 3.1 + vL.z * 2.3, vL.y * 3.7)).g;
  }
  if (rug > .55) {
    // De noche, una luz tenue propia para que Praditos no se pierda. Borde encendido, como el pelo a contraluz.
    borde = c * vec3(.105, .088, .066) * NOCHE * (.6 + .4 * N.y)
          + c * (uCielo.rgb * .55 + uLuzC.rgb * .22 * sat(dot(-V, L) * .5 + .6)) * pow(1. - sat(dot(N, V)), 3.) * mix(.45, 1., pelo);
  }
  ao *= 1. - vPiso.y * exp(-max(vP.y, 0.) * .55) * .40;
  float nl = dot(N, L), d = sat((nl + pasa) / (1. + pasa));
  // A contraluz recibe algo de relleno: la cara siempre se tiene que ver.
  vec3 relleno = uLuzC.rgb * .135 * sat(dot(N, V)) * uAstro.w;
  vec3 luces = uLuzC.rgb * d * vSol * mix(.55, 1., ao) + (ambiente(N) * 1.34 + relleno) * ao + lamparas(vPiso.x, vP.y, .45 + .35 * abs(N.y));
  vec3 r = c * luces + uLuzC.rgb * vSol * (ggx(N, V, L, rug, f0) * sat(nl) + brillo * sat(nl + .35) * (c + .12));
  o = vec4((r + borde * ao) * vNie.a + vNie.rgb, a);
}
