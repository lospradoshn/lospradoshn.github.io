// Alambre tejido visto de frente: malla ciclón y serpentina. De cerca se ven los hilos; de lejos, un velo parejo.
in vec3 vP;
in vec3 vN;
in vec4 vC;
in vec2 vUV;
flat in uvec4 vM;
flat in vec3 vT;
out vec4 o;

float trazo(float d, float w, float px) { return sat((w - d) / px + .5) * min(1., 2. * w / px + .15); }

void main() {
  vec2 p = vUV;
  float px = max(length(fwidth(p)) * .7, 1e-4), a, velo;
  if (vM.x == 17u) {
    vec2 q = vec2(p.x + p.y, p.x - p.y) / .078;
    vec2 d = abs(fract(q) - .5) * .078 * .7071;
    a = max(trazo(d.x, .0016, px), trazo(d.y, .0016, px));
    velo = .115;
    a = mix(a, velo, smoothstep(.008, .030, px));
  } else {
    // Aros encimados a lo largo del muro.
    float x = p.x / .17, d = 9.;
    for (int i = -1; i <= 2; i++) d = min(d, abs(length(vec2((fract(x) - float(i)) * .17, p.y - .20)) - .185));
    a = trazo(d, .0034, px) + .55 * trazo(abs(p.y - .03), .002, px) + .55 * trazo(abs(p.y - .37), .002, px);
    velo = .17;
    a = mix(min(a, 1.), velo, smoothstep(.012, .050, px));
  }
  if (a < .004) discard;
  vec3 c = lin(vC.rgb) * (uCielo.rgb * 1.05 + uLuzC.rgb * .36);
  o = vec4(conNiebla(c, vP) * a, a);
}
