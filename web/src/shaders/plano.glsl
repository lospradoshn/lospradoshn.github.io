// El plano de la residencial, igual que en `trazado.rs`. Las primeras filas dicen dónde empieza cada lista y cuántos
// elementos trae. Cada calle ocupa cuatro: sus dos extremos; medio ancho, orden de paso y dónde se corta; y la recta en
// que su concreto se junta con el de otra calle en cada punta (un punto y su normal).
layout(std140) uniform Plano { vec4 uD[480]; };
#define CALLES 0
#define VIAS 1
#define CONTORNO 2
#define SENDEROS 3
#define LAMPARAS 4
#define ANILLOS 5
#define CUADRO 6
#define ANTESALA 7
#define BOCA 8
#define GRAVA 9
#define TIERRA 10
float seg(vec2 p, vec2 a, vec2 b) {
  vec2 q = p - a, r = b - a;
  return length(q - r * sat(dot(q, r) / dot(r, r)));
}
