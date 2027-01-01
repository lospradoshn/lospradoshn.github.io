//! Constructor de mallas: cajas, techos, tubos y formas de revolución, con material y color por vértice.

use crate::mates::*;

/// Materiales que entiende el sombreador (`materiales.glsl`). El número viaja en cada vértice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mat {
    Pintura = 0,
    Teja = 1,
    Lamina = 2,
    Vidrio = 3,
    Madera = 4,
    Concreto = 5,
    Corteza = 6,
    Metal = 7,
    Mate = 8,
    Bloque = 9,
    Seto = 10,
    Pelo = 11,
    Luz = 12,
    Tierra = 13,
    Rotulo = 14,
    Piedra = 15,
    /// Letreros de las señales: el color de fondo lo da la pieza; las letras van oscuras, o blancas si `luz` es 255.
    Letrero = 16,
    /// Alambres que se dibujan aparte, con transparencia.
    Ciclon = 17,
    Serpentina = 18,
    /// Césped sobre piezas levantadas del suelo, como las jardineras.
    Cesped = 19,
    /// El tablero del aviso a los vecinos, con su propia textura.
    Aviso = 20,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub p: [f32; 3],
    pub n: [i8; 4],
    /// Color sRGB y rugosidad.
    pub c: [u8; 4],
    /// Metros sobre la superficie, para tejas, tablas y juntas.
    pub uv: [f32; 2],
    /// Material, orden de construcción (0 = siempre visible), luz propia y sombra de contacto (255 = ninguna).
    pub m: [u8; 4],
}

pub const TAM_VERT: usize = std::mem::size_of::<Vert>();

pub fn n8(n: V3) -> [i8; 4] {
    let f = |x: f32| (x.clamp(-1.0, 1.0) * 127.0).round() as i8;
    [f(n.x), f(n.y), f(n.z), 0]
}

/// Aspecto con que se pinta lo que se agrega a la malla.
#[derive(Clone, Copy, Debug)]
pub struct Pinta {
    pub color: [u8; 3],
    pub rug: f32,
    pub mat: Mat,
    pub luz: u8,
}

pub const fn pinta(color: u32, rug: f32, mat: Mat) -> Pinta {
    Pinta { color: hex(color), rug, mat, luz: 0 }
}

impl Pinta {
    pub fn con_luz(self, luz: u8) -> Pinta {
        Pinta { luz, ..self }
    }
    pub fn tono(self, k: f32) -> Pinta {
        let f = |c: u8| (c as f32 * k).clamp(0.0, 255.0) as u8;
        Pinta { color: [f(self.color[0]), f(self.color[1]), f(self.color[2])], ..self }
    }
}

#[derive(Clone, Debug)]
pub struct Malla {
    pub v: Vec<Vert>,
    pub i: Vec<u32>,
    pub m: M4,
    pub orden: u8,
}

impl Default for Malla {
    fn default() -> Self {
        Malla { v: Vec::new(), i: Vec::new(), m: M4::ID, orden: 0 }
    }
}

impl Malla {
    pub fn new() -> Malla {
        Malla::default()
    }

    pub fn vert(&mut self, p: V3, n: V3, uv: V2, k: Pinta, ao: f32) -> u32 {
        let q = self.m.punto(p);
        let n = self.m.dir(n).norm();
        self.v.push(Vert {
            p: q.arr(),
            n: n8(n),
            c: [k.color[0], k.color[1], k.color[2], (sat(k.rug) * 255.0) as u8],
            uv: [uv.x, uv.y],
            m: [k.mat as u8, self.orden, k.luz, (sat(ao) * 255.0) as u8],
        });
        self.v.len() as u32 - 1
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.i.extend([a, b, c]);
    }

    /// Cuadrilátero plano, en orden contrario a las agujas del reloj visto desde afuera.
    /// `uv` sale en metros: x a lo largo de a→b, y a lo largo de a→d.
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, k: Pinta) {
        self.quad_ao(a, b, c, d, k, [1.0; 4]);
    }

    pub fn quad_ao(&mut self, a: V3, b: V3, c: V3, d: V3, k: Pinta, ao: [f32; 4]) {
        let n = (b - a).cross(d - a).norm();
        let n = if n.len2() < 0.5 { (c - a).cross(d - a).norm() } else { n };
        let u = (b - a).norm();
        let w = n.cross(u);
        let uv = |p: V3| v2((p - a).dot(u), (p - a).dot(w));
        let i = [self.vert(a, n, uv(a), k, ao[0]), self.vert(b, n, uv(b), k, ao[1]), self.vert(c, n, uv(c), k, ao[2]), self.vert(d, n, uv(d), k, ao[3])];
        self.tri(i[0], i[1], i[2]);
        self.tri(i[0], i[2], i[3]);
    }

    pub fn triangulo(&mut self, a: V3, b: V3, c: V3, k: Pinta) {
        let n = (b - a).cross(c - a).norm();
        let u = (b - a).norm();
        let w = n.cross(u);
        let uv = |p: V3| v2((p - a).dot(u), (p - a).dot(w));
        let i = [self.vert(a, n, uv(a), k, 1.0), self.vert(b, n, uv(b), k, 1.0), self.vert(c, n, uv(c), k, 1.0)];
        self.tri(i[0], i[1], i[2]);
    }

    /// Caja entre dos esquinas. Las paredes se oscurecen un poco cerca del suelo si toca y = 0.
    pub fn caja(&mut self, a: V3, b: V3, k: Pinta) {
        self.caja_caras(a, b, k, 0b111111);
    }

    /// `caras`: bits +x, −x, +y, −y, +z, −z.
    pub fn caja_caras(&mut self, a: V3, b: V3, k: Pinta, caras: u8) {
        let (l, h) = (a.min(b), a.max(b));
        let p = |x: bool, y: bool, z: bool| v3(if x { h.x } else { l.x }, if y { h.y } else { l.y }, if z { h.z } else { l.z });
        let s = if l.y < 0.03 && h.y - l.y > 0.5 { 0.62 } else { 1.0 };
        let ao = [s, s, 1.0, 1.0];
        let (f, t) = (false, true);
        if caras & 1 != 0 {
            self.quad_ao(p(t, f, t), p(t, f, f), p(t, t, f), p(t, t, t), k, ao);
        }
        if caras & 2 != 0 {
            self.quad_ao(p(f, f, f), p(f, f, t), p(f, t, t), p(f, t, f), k, ao);
        }
        if caras & 4 != 0 {
            self.quad(p(f, t, t), p(t, t, t), p(t, t, f), p(f, t, f), k);
        }
        if caras & 8 != 0 {
            self.quad(p(f, f, f), p(t, f, f), p(t, f, t), p(f, f, t), k);
        }
        if caras & 16 != 0 {
            self.quad_ao(p(f, f, t), p(t, f, t), p(t, t, t), p(f, t, t), k, ao);
        }
        if caras & 32 != 0 {
            self.quad_ao(p(t, f, f), p(f, f, f), p(f, t, f), p(t, t, f), k, ao);
        }
    }

    /// Techo a cuatro aguas sobre un rectángulo, con alero. Devuelve la altura de la cumbrera.
    pub fn techo_4(&mut self, a: V2, b: V2, y: f32, pend: f32, alero: f32, k: Pinta, borde: Pinta) -> f32 {
        let (l, h) = (a.min(b) - v2(alero, alero), a.max(b) + v2(alero, alero));
        let (w, d) = (h.x - l.x, h.y - l.y);
        let r = w.min(d) * 0.5;
        let y0 = y - 0.02;
        let y1 = y0 + r * pend;
        let (c0, c1) = if w >= d { (v3(l.x + r, y1, l.y + r), v3(h.x - r, y1, l.y + r)) } else { (v3(l.x + r, y1, l.y + r), v3(l.x + r, y1, h.y - r)) };
        let e = [v3(l.x, y0, l.y), v3(h.x, y0, l.y), v3(h.x, y0, h.y), v3(l.x, y0, h.y)];
        if w >= d {
            self.quad(e[2], e[1], c1, c1, k);
            self.quad(e[0], e[3], c0, c0, k);
            self.quad(e[3], e[2], c1, c0, k);
            self.quad(e[1], e[0], c0, c1, k);
        } else {
            self.quad(e[2], e[1], c0, c1, k);
            self.quad(e[0], e[3], c1, c0, k);
            self.quad(e[3], e[2], c1, c1, k);
            self.quad(e[1], e[0], c0, c0, k);
        }
        self.fascia(&e, 0.18, borde);
        y1
    }

    /// Techo a dos aguas con la cumbrera a lo largo de x. Cierra los hastiales con `muro`.
    #[allow(clippy::too_many_arguments)]
    pub fn techo_2(&mut self, a: V2, b: V2, y: f32, pend: f32, alero: f32, k: Pinta, borde: Pinta, muro: Pinta) -> f32 {
        let (l, h) = (a.min(b), a.max(b));
        let zc = (l.y + h.y) * 0.5;
        let (z0, z1) = (l.y - alero, h.y + alero);
        let (x0, x1) = (l.x - alero * 0.8, h.x + alero * 0.8);
        let y1 = y + (h.y - l.y) * 0.5 * pend;
        let ye = y - alero * pend;
        self.quad(v3(x0, ye, z1), v3(x1, ye, z1), v3(x1, y1, zc), v3(x0, y1, zc), k);
        self.quad(v3(x1, ye, z0), v3(x0, ye, z0), v3(x0, y1, zc), v3(x1, y1, zc), k);
        // Cara de abajo, para que el alero no se vea hueco.
        let g = 0.12;
        self.quad(v3(x1, ye - g, z1), v3(x0, ye - g, z1), v3(x0, y1 - g, zc), v3(x1, y1 - g, zc), borde);
        self.quad(v3(x0, ye - g, z0), v3(x1, ye - g, z0), v3(x1, y1 - g, zc), v3(x0, y1 - g, zc), borde);
        for (x, s) in [(x1, 1.0f32), (x0, -1.0)] {
            for (zz, w) in [(z1, 1.0f32), (z0, -1.0)] {
                let (p, q) = (v3(x, ye, zz), v3(x, y1, zc));
                let d = v3(0.0, -g, 0.0);
                if s * w > 0.0 {
                    self.quad(p + d, q + d, q, p, borde);
                } else {
                    self.quad(q + d, p + d, p, q, borde);
                }
            }
        }
        self.quad(v3(x0, ye - g, z1), v3(x1, ye - g, z1), v3(x1, ye, z1), v3(x0, ye, z1), borde);
        self.quad(v3(x1, ye - g, z0), v3(x0, ye - g, z0), v3(x0, ye, z0), v3(x1, ye, z0), borde);
        self.triangulo(v3(h.x, y, h.y), v3(h.x, y, l.y), v3(h.x, y1 - g, zc), muro);
        self.triangulo(v3(l.x, y, l.y), v3(l.x, y, h.y), v3(l.x, y1 - g, zc), muro);
        y1
    }

    /// Tabla alrededor de un borde de techo y su cara inferior.
    fn fascia(&mut self, e: &[V3; 4], alto: f32, k: Pinta) {
        let d = v3(0.0, -alto, 0.0);
        for i in 0..4 {
            let (p, q) = (e[(i + 1) % 4], e[i]);
            self.quad(p + d, q + d, q, p, k);
        }
        self.quad(e[0] + d, e[1] + d, e[2] + d, e[3] + d, k);
    }

    /// Tubo que sigue un camino, con radio por punto. `tapas` cierra los extremos.
    pub fn tubo(&mut self, camino: &[V3], radio: &[f32], lados: usize, k: Pinta, tapas: bool) {
        self.tubo_con(camino, radio, lados, k, tapas, |_, _, r| r, 1.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tubo_con(&mut self, camino: &[V3], radio: &[f32], lados: usize, k: Pinta, tapas: bool, forma: impl Fn(usize, f32, f32) -> f32, ao0: f32) {
        let n = camino.len();
        if n < 2 {
            return;
        }
        let dir = |i: usize| (camino[(i + 1).min(n - 1)] - camino[i.saturating_sub(1)]).norm();
        let (mut u, _) = dir(0).base();
        let base = self.v.len() as u32;
        let mut largo = 0.0;
        for i in 0..n {
            let d = dir(i);
            u = (u - d * u.dot(d)).norm();
            if u.len2() < 0.5 {
                u = d.base().0;
            }
            let w = d.cross(u);
            if i > 0 {
                largo += (camino[i] - camino[i - 1]).len();
            }
            let ao = if i == 0 { ao0 } else { 1.0 };
            for j in 0..=lados {
                let a = j as f32 / lados as f32 * TAU;
                let r = forma(i, a, radio[i]);
                let nn = u * a.cos() + w * a.sin();
                self.vert(camino[i] + nn * r, nn, v2(a / TAU * (radio[0] * TAU).max(0.2), largo), k, ao);
            }
        }
        let fila = lados as u32 + 1;
        for i in 0..n as u32 - 1 {
            for j in 0..lados as u32 {
                let a = base + i * fila + j;
                self.tri(a, a + 1, a + fila + 1);
                self.tri(a, a + fila + 1, a + fila);
            }
        }
        if tapas {
            for (i, s) in [(0usize, -1.0f32), (n - 1, 1.0)] {
                let d = dir(i) * s;
                let c = self.vert(camino[i], d, v2(0.0, 0.0), k, 1.0);
                let ini = base + i as u32 * fila;
                let mut anillo = Vec::with_capacity(lados + 1);
                for j in 0..=lados as u32 {
                    let o = self.v[(ini + j) as usize];
                    self.v.push(Vert { n: n8(self.m.dir(d).norm()), ..o });
                    anillo.push(self.v.len() as u32 - 1);
                }
                for j in 0..lados {
                    if s > 0.0 {
                        self.tri(c, anillo[j], anillo[j + 1]);
                    } else {
                        self.tri(c, anillo[j + 1], anillo[j]);
                    }
                }
            }
        }
    }

    pub fn cilindro(&mut self, a: V3, b: V3, ra: f32, rb: f32, lados: usize, k: Pinta) {
        self.tubo(&[a, b], &[ra, rb], lados, k, true);
    }

    /// Forma de revolución alrededor del eje vertical que pasa por `o`. Perfil de abajo hacia arriba: (radio, altura).
    pub fn torno(&mut self, o: V3, perfil: &[(f32, f32)], lados: usize, k: Pinta) {
        let base = self.v.len() as u32;
        for (i, (r, y)) in perfil.iter().enumerate() {
            let a = perfil[i.saturating_sub(1)];
            let b = perfil[(i + 1).min(perfil.len() - 1)];
            let t = v2(b.0 - a.0, b.1 - a.1).norm();
            for j in 0..=lados {
                let g = j as f32 / lados as f32 * TAU;
                let d = v3(g.cos(), 0.0, g.sin());
                self.vert(o + d * *r + v3(0.0, *y, 0.0), d * t.y - v3(0.0, t.x, 0.0), v2(g * r.max(0.1), *y), k, 1.0);
            }
        }
        let f = lados as u32 + 1;
        for i in 0..perfil.len() as u32 - 1 {
            for j in 0..lados as u32 {
                let a = base + i * f + j;
                self.tri(a, a + f + 1, a + 1);
                self.tri(a, a + f, a + f + 1);
            }
        }
    }

    pub fn esfera(&mut self, o: V3, r: V3, lados: usize, k: Pinta) {
        let filas = (lados / 2).max(3);
        let base = self.v.len() as u32;
        for i in 0..=filas {
            let a = i as f32 / filas as f32 * PI;
            for j in 0..=lados {
                let b = j as f32 / lados as f32 * TAU;
                let d = v3(a.sin() * b.cos(), -a.cos(), a.sin() * b.sin());
                self.vert(o + d * r, v3(d.x / r.x, d.y / r.y, d.z / r.z).norm(), v2(b, a), k, 1.0);
            }
        }
        let f = lados as u32 + 1;
        for i in 0..filas as u32 {
            for j in 0..lados as u32 {
                let a = base + i * f + j;
                self.tri(a, a + f + 1, a + 1);
                self.tri(a, a + f, a + f + 1);
            }
        }
    }

    /// Prisma recto de base convexa (puntos en orden contrario al reloj vistos desde arriba, z hacia el sur).
    pub fn prisma(&mut self, base: &[V2], y0: f32, y1: f32, k: Pinta, tapa: Pinta) {
        let n = base.len();
        for i in 0..n {
            let (a, b) = (base[i], base[(i + 1) % n]);
            self.quad(a.y(y0), b.y(y0), b.y(y1), a.y(y1), k);
        }
        let ids: Vec<u32> = base.iter().map(|p| self.vert(p.y(y1), V3::ARRIBA, *p, tapa, 1.0)).collect();
        for i in 1..n - 1 {
            self.tri(ids[0], ids[i], ids[i + 1]);
        }
    }

    /// Agrega otra malla con la transformación actual.
    pub fn junta(&mut self, o: &Malla) {
        let b = self.v.len() as u32;
        for v in &o.v {
            let n = self.m.dir(v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32)).norm();
            self.v.push(Vert { p: self.m.punto(v3(v.p[0], v.p[1], v.p[2])).arr(), n: n8(n), m: [v.m[0], self.orden, v.m[2], v.m[3]], ..*v });
        }
        self.i.extend(o.i.iter().map(|i| i + b));
    }

    /// Centro y radio de la esfera que la contiene.
    pub fn esfera_limite(&self) -> (V3, f32) {
        let mut a = v3(f32::MAX, f32::MAX, f32::MAX);
        let mut b = -a;
        for v in &self.v {
            let p = v3(v.p[0], v.p[1], v.p[2]);
            a = a.min(p);
            b = b.max(p);
        }
        ((a + b) * 0.5, (b - a).len() * 0.5)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Volumen con signo: positivo si las caras miran hacia afuera.
    fn volumen(m: &Malla) -> f32 {
        let p = |i: u32| {
            let q = m.v[i as usize].p;
            v3(q[0], q[1], q[2])
        };
        m.i.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2]))) / 6.0).sum()
    }
    /// Todas las normales deben mirar hacia el mismo lado que su triángulo.
    fn normales_bien(m: &Malla) -> bool {
        m.i.chunks(3).all(|t| {
            let q = |i: u32| {
                let v = m.v[i as usize];
                (v3(v.p[0], v.p[1], v.p[2]), v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32))
            };
            let ((a, na), (b, nb), (c, nc)) = (q(t[0]), q(t[1]), q(t[2]));
            let g = (b - a).cross(c - a);
            g.len() < 1e-6 || g.dot(na + nb + nc) > 0.0
        })
    }

    const K: Pinta = pinta(0xffffff, 0.8, Mat::Pintura);

    #[test]
    fn solidos_cerrados_hacia_afuera() {
        let mut m = Malla::new();
        m.caja(v3(-1.0, 0.0, -2.0), v3(1.0, 3.0, 2.0), K);
        assert!((volumen(&m) - 24.0).abs() < 1e-3);
        assert!(normales_bien(&m));

        let mut m = Malla::new();
        m.esfera(v3(0.0, 0.0, 0.0), v3(1.0, 1.0, 1.0), 32, K);
        assert!((volumen(&m) - 4.18).abs() < 0.12, "{}", volumen(&m));
        assert!(normales_bien(&m));

        let mut m = Malla::new();
        m.cilindro(v3(0.0, 0.0, 0.0), v3(0.0, 2.0, 0.0), 1.0, 1.0, 40, K);
        assert!((volumen(&m) - 6.28).abs() < 0.1, "{}", volumen(&m));
        assert!(normales_bien(&m));

        let mut m = Malla::new();
        m.torno(V3::CERO, &[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)], 40, K);
        assert!((volumen(&m) - 6.28).abs() < 0.1, "{}", volumen(&m));
    }

    #[test]
    fn techos_miran_hacia_arriba() {
        for ancho in [6.0, 14.0] {
            let mut m = Malla::new();
            m.techo_4(v2(0.0, 0.0), v2(ancho, 9.0), 3.0, 0.45, 0.6, K, K);
            assert!(normales_bien(&m));
            assert!(volumen(&m) > 0.0);
        }
        let mut m = Malla::new();
        m.techo_2(v2(0.0, 0.0), v2(8.0, 6.0), 3.0, 0.5, 0.5, K, K, K);
        assert!(normales_bien(&m));
        let mut m = Malla::new();
        m.prisma(&[v2(0.0, 0.0), v2(0.0, 2.0), v2(2.0, 2.0), v2(2.0, 0.0)], 0.0, 1.0, K, K);
        assert!(normales_bien(&m));
    }

    #[test]
    fn el_vertice_mide_lo_que_espera_webgl() {
        assert_eq!(TAM_VERT, 32);
    }
}
