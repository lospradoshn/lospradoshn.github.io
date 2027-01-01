//! Vectores, matrices, azar y ruido. Lo mínimo que la maqueta necesita, sin dependencias.
//! Unidades en metros. x = este, y = arriba, z = sur.

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
pub const fn v2(x: f32, y: f32) -> V2 {
    V2 { x, y }
}

macro_rules! ops {
    ($t:ident, $($c:ident),+) => {
        impl Add for $t { type Output = $t; fn add(self, o: $t) -> $t { $t { $($c: self.$c + o.$c),+ } } }
        impl Sub for $t { type Output = $t; fn sub(self, o: $t) -> $t { $t { $($c: self.$c - o.$c),+ } } }
        impl Mul for $t { type Output = $t; fn mul(self, o: $t) -> $t { $t { $($c: self.$c * o.$c),+ } } }
        impl Mul<f32> for $t { type Output = $t; fn mul(self, k: f32) -> $t { $t { $($c: self.$c * k),+ } } }
        impl Div<f32> for $t { type Output = $t; fn div(self, k: f32) -> $t { $t { $($c: self.$c / k),+ } } }
        impl Neg for $t { type Output = $t; fn neg(self) -> $t { $t { $($c: -self.$c),+ } } }
        impl AddAssign for $t { fn add_assign(&mut self, o: $t) { $(self.$c += o.$c;)+ } }
        impl SubAssign for $t { fn sub_assign(&mut self, o: $t) { $(self.$c -= o.$c;)+ } }
        impl $t {
            pub fn dot(self, o: $t) -> f32 { 0.0 $(+ self.$c * o.$c)+ }
            pub fn len2(self) -> f32 { self.dot(self) }
            pub fn len(self) -> f32 { self.len2().sqrt() }
            pub fn norm(self) -> $t { let l = self.len(); if l > 1e-9 { self / l } else { self } }
            pub fn lerp(self, o: $t, t: f32) -> $t { self + (o - self) * t }
            pub fn min(self, o: $t) -> $t { $t { $($c: self.$c.min(o.$c)),+ } }
            pub fn max(self, o: $t) -> $t { $t { $($c: self.$c.max(o.$c)),+ } }
        }
    };
}
ops!(V3, x, y, z);
ops!(V2, x, y);

impl V3 {
    pub const CERO: V3 = v3(0.0, 0.0, 0.0);
    pub const ARRIBA: V3 = v3(0.0, 1.0, 0.0);
    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn xz(self) -> V2 {
        v2(self.x, self.z)
    }
    pub fn arr(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
    /// Gira alrededor del eje vertical. Ángulo positivo: de este hacia norte.
    pub fn gira_y(self, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        v3(self.x * c + self.z * s, self.y, -self.x * s + self.z * c)
    }
    /// Gira alrededor de un eje unitario.
    pub fn gira(self, eje: V3, a: f32) -> V3 {
        let (s, c) = a.sin_cos();
        self * c + eje.cross(self) * s + eje * (eje.dot(self) * (1.0 - c))
    }
    /// Dos direcciones perpendiculares a esta.
    pub fn base(self) -> (V3, V3) {
        let a = if self.y.abs() < 0.9 { V3::ARRIBA } else { v3(1.0, 0.0, 0.0) };
        let u = a.cross(self).norm();
        (u, self.cross(u))
    }
}

impl V2 {
    pub fn perp(self) -> V2 {
        v2(-self.y, self.x)
    }
    pub fn cruz(self, o: V2) -> f32 {
        self.x * o.y - self.y * o.x
    }
    pub fn y(self, y: f32) -> V3 {
        v3(self.x, y, self.y)
    }
    pub fn gira(self, a: f32) -> V2 {
        let (s, c) = a.sin_cos();
        v2(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

pub fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}
pub fn mezcla(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn suave(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}
/// Mínimo suave: une dos distancias redondeando la esquina con radio cercano a `k`.
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Matriz 4×4 por columnas, como la espera WebGL.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M4(pub [f32; 16]);

impl M4 {
    pub const ID: M4 = M4([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);

    pub fn ejes(x: V3, y: V3, z: V3, o: V3) -> M4 {
        M4([x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, o.x, o.y, o.z, 1.0])
    }
    pub fn mueve(o: V3) -> M4 {
        M4::ejes(v3(1.0, 0.0, 0.0), V3::ARRIBA, v3(0.0, 0.0, 1.0), o)
    }
    pub fn escala(s: V3) -> M4 {
        M4::ejes(v3(s.x, 0.0, 0.0), v3(0.0, s.y, 0.0), v3(0.0, 0.0, s.z), V3::CERO)
    }
    pub fn gira_y(a: f32) -> M4 {
        M4::ejes(v3(1.0, 0.0, 0.0).gira_y(a), V3::ARRIBA, v3(0.0, 0.0, 1.0).gira_y(a), V3::CERO)
    }
    pub fn gira(eje: V3, a: f32) -> M4 {
        M4::ejes(v3(1.0, 0.0, 0.0).gira(eje, a), V3::ARRIBA.gira(eje, a), v3(0.0, 0.0, 1.0).gira(eje, a), V3::CERO)
    }
    /// Coloca un objeto: posición en el suelo, giro vertical y tamaño.
    pub fn coloca(o: V3, giro: f32, s: f32) -> M4 {
        M4::mueve(o) * M4::gira_y(giro) * M4::escala(v3(s, s, s))
    }
    pub fn punto(&self, p: V3) -> V3 {
        let m = &self.0;
        v3(m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12], m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13], m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14])
    }
    pub fn dir(&self, p: V3) -> V3 {
        let m = &self.0;
        v3(m[0] * p.x + m[4] * p.y + m[8] * p.z, m[1] * p.x + m[5] * p.y + m[9] * p.z, m[2] * p.x + m[6] * p.y + m[10] * p.z)
    }
    /// Proyecta un punto a coordenadas de recorte divididas (x, y en −1..1; z de profundidad; w).
    pub fn proyecta(&self, p: V3) -> (V3, f32) {
        let m = &self.0;
        let q = self.punto(p);
        let w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        (q / if w.abs() < 1e-6 { 1e-6 } else { w }, w)
    }
    pub fn mira(ojo: V3, objetivo: V3, arriba: V3) -> M4 {
        let f = (objetivo - ojo).norm();
        let r = f.cross(arriba).norm();
        let u = r.cross(f);
        M4([r.x, u.x, -f.x, 0.0, r.y, u.y, -f.y, 0.0, r.z, u.z, -f.z, 0.0, -r.dot(ojo), -u.dot(ojo), f.dot(ojo), 1.0])
    }
    /// Perspectiva con desplazamiento del centro óptico (`dx`, `dy` en unidades de recorte).
    pub fn perspectiva(fov_y: f32, aspecto: f32, cerca: f32, lejos: f32, dx: f32, dy: f32) -> M4 {
        let f = 1.0 / (fov_y * 0.5).tan();
        let k = 1.0 / (cerca - lejos);
        M4([f / aspecto, 0.0, 0.0, 0.0, 0.0, f, 0.0, 0.0, -dx, -dy, (lejos + cerca) * k, -1.0, 0.0, 0.0, 2.0 * lejos * cerca * k, 0.0])
    }
    pub fn orto(medio_x: f32, medio_y: f32, cerca: f32, lejos: f32) -> M4 {
        let k = 1.0 / (cerca - lejos);
        M4([1.0 / medio_x, 0.0, 0.0, 0.0, 0.0, 1.0 / medio_y, 0.0, 0.0, 0.0, 0.0, 2.0 * k, 0.0, 0.0, 0.0, (lejos + cerca) * k, 1.0])
    }
    pub fn inversa(&self) -> M4 {
        let m = &self.0;
        let c = |a: usize, b: usize, c: usize, d: usize| m[a] * m[b] - m[c] * m[d];
        let (s0, s1, s2) = (c(0, 5, 4, 1), c(0, 6, 4, 2), c(0, 7, 4, 3));
        let (s3, s4, s5) = (c(1, 6, 5, 2), c(1, 7, 5, 3), c(2, 7, 6, 3));
        let (c5, c4, c3) = (c(10, 15, 14, 11), c(9, 15, 13, 11), c(9, 14, 13, 10));
        let (c2, c1, c0) = (c(8, 15, 12, 11), c(8, 14, 12, 10), c(8, 13, 12, 9));
        let k = 1.0 / (s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0);
        M4([
            (m[5] * c5 - m[6] * c4 + m[7] * c3) * k,
            (-m[1] * c5 + m[2] * c4 - m[3] * c3) * k,
            (m[13] * s5 - m[14] * s4 + m[15] * s3) * k,
            (-m[9] * s5 + m[10] * s4 - m[11] * s3) * k,
            (-m[4] * c5 + m[6] * c2 - m[7] * c1) * k,
            (m[0] * c5 - m[2] * c2 + m[3] * c1) * k,
            (-m[12] * s5 + m[14] * s2 - m[15] * s1) * k,
            (m[8] * s5 - m[10] * s2 + m[11] * s1) * k,
            (m[4] * c4 - m[5] * c2 + m[7] * c0) * k,
            (-m[0] * c4 + m[1] * c2 - m[3] * c0) * k,
            (m[12] * s4 - m[13] * s2 + m[15] * s0) * k,
            (-m[8] * s4 + m[9] * s2 - m[11] * s0) * k,
            (-m[4] * c3 + m[5] * c1 - m[6] * c0) * k,
            (m[0] * c3 - m[1] * c1 + m[2] * c0) * k,
            (-m[12] * s3 + m[13] * s1 - m[14] * s0) * k,
            (m[8] * s3 - m[9] * s1 + m[10] * s0) * k,
        ])
    }
}

impl Mul for M4 {
    type Output = M4;
    fn mul(self, o: M4) -> M4 {
        let mut r = [0.0; 16];
        for c in 0..4 {
            for f in 0..4 {
                r[c * 4 + f] = (0..4).map(|k| self.0[k * 4 + f] * o.0[c * 4 + k]).sum();
            }
        }
        M4(r)
    }
}

/// Generador de azar repetible (PCG). La misma semilla da siempre la misma maqueta.
#[derive(Clone, Debug)]
pub struct Azar(u64);

impl Azar {
    pub fn new(semilla: u64) -> Azar {
        let mut a = Azar(semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03);
        a.u32();
        a.u32();
        a
    }
    pub fn u32(&mut self) -> u32 {
        let s = self.0;
        self.0 = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let x = (((s >> 18) ^ s) >> 27) as u32;
        x.rotate_right((s >> 59) as u32)
    }
    /// De 0 a 1, sin llegar a 1.
    pub fn f(&mut self) -> f32 {
        (self.u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn en(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn n(&mut self, n: usize) -> usize {
        (self.f() * n as f32) as usize
    }
    pub fn si(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn de<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.n(v.len())]
    }
    /// Dirección al azar sobre la esfera.
    pub fn dir(&mut self) -> V3 {
        let y = self.en(-1.0, 1.0);
        let a = self.en(0.0, TAU);
        let r = (1.0 - y * y).max(0.0).sqrt();
        v3(r * a.cos(), y, r * a.sin())
    }
}

fn dado(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343) ^ (y as u32).wrapping_mul(0xD816_3841) ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h = (h ^ (h >> 13)).wrapping_mul(0x5BD1_E995);
    h ^= h >> 15;
    (h & 0xFF_FFFF) as f32 / 16_777_216.0
}

/// Ruido de valores en tres dimensiones, de 0 a 1.
pub fn ruido3(p: V3) -> f32 {
    let (ix, iy, iz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy, fz) = (s(p.x - ix), s(p.y - iy), s(p.z - iz));
    let (i, j, k) = (ix as i32, iy as i32, iz as i32);
    let e = |a, b, c| dado(i + a, j + b, k + c);
    let cara = |c| mezcla(mezcla(e(0, 0, c), e(1, 0, c), fx), mezcla(e(0, 1, c), e(1, 1, c), fx), fy);
    mezcla(cara(0), cara(1), fz)
}
/// El mismo ruido en un plano (la mitad del primer piso de casillas). Las montañas lo piden millones de veces, casi siempre
/// en las mismas casillas: se guardan las últimas.
pub fn ruido2(p: V2) -> f32 {
    const N: usize = 2048;
    thread_local! {
        static YA: std::cell::RefCell<Vec<(i32, i32, [f32; 8])>> = std::cell::RefCell::new(vec![(i32::MAX, 0, [0.0; 8]); N]);
    }
    let (ix, iy) = (p.x.floor(), p.y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (s(p.x - ix), s(p.y - iy));
    let (i, j) = (ix as i32, iy as i32);
    let e = YA.with_borrow_mut(|ya| {
        let c = &mut ya[(i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663)) as usize & (N - 1)];
        if (c.0, c.1) != (i, j) {
            *c = (i, j, std::array::from_fn(|q| dado(i + (q & 1) as i32, j + (q >> 1 & 1) as i32, (q >> 2) as i32)));
        }
        c.2
    });
    let cara = |c: usize| mezcla(mezcla(e[c], e[c + 1], fx), mezcla(e[c + 2], e[c + 3], fx), fy);
    mezcla(cara(0), cara(4), 0.5)
}
/// Suma de octavas de ruido, de 0 a 1.
pub fn fbm2(mut p: V2, octavas: u32) -> f32 {
    let (mut s, mut a, mut t) = (0.0, 0.5, 0.0);
    for _ in 0..octavas {
        s += ruido2(p) * a;
        t += a;
        a *= 0.5;
        p = v2(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + v2(17.3, 9.1);
    }
    s / t
}

/// Curva suave que pasa por los puntos (Catmull-Rom). `t` va de 0 a `n − 1`.
pub fn curva(p: &[V3], t: f32) -> V3 {
    let n = p.len();
    let i = (t.floor() as usize).min(n.saturating_sub(2));
    let f = t - i as f32;
    let e = |k: isize| p[(i as isize + k).clamp(0, n as isize - 1) as usize];
    let (a, b, c, d) = (e(-1), e(0), e(1), e(2));
    (b * 2.0 + (c - a) * f + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (f * f) + (b * 3.0 - a - c * 3.0 + d) * (f * f * f)) * 0.5
}

/// Distancia de un punto a un segmento.
pub fn dist_seg(p: V2, a: V2, b: V2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = sat(pa.dot(ba) / ba.len2().max(1e-9));
    (pa - ba * h).len()
}

/// Color sRGB en hexadecimal a componentes 0..255.
pub const fn hex(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn inversa_deshace() {
        let m = M4::perspectiva(0.8, 1.6, 0.5, 900.0, 0.2, -0.1) * M4::mira(v3(3.0, 9.0, 20.0), v3(-4.0, 1.0, 0.0), V3::ARRIBA);
        let i = m * m.inversa();
        for (a, b) in i.0.iter().zip(M4::ID.0) {
            assert!((a - b).abs() < 1e-3, "{a} {b}");
        }
    }

    #[test]
    fn azar_repetible_y_en_rango() {
        let (mut a, mut b) = (Azar::new(7), Azar::new(7));
        let mut suma = 0.0;
        for _ in 0..4000 {
            let x = a.f();
            assert_eq!(x, b.f());
            assert!((0.0..1.0).contains(&x));
            suma += x;
        }
        assert!((suma / 4000.0 - 0.5).abs() < 0.03);
    }

    #[test]
    fn la_curva_pasa_por_sus_puntos() {
        let p = [v3(0.0, 0.0, 0.0), v3(1.0, 5.0, 0.0), v3(4.0, 2.0, 1.0), v3(9.0, 0.0, 3.0)];
        for (i, q) in p.iter().enumerate() {
            assert!((curva(&p, i as f32) - *q).len() < 1e-4);
        }
    }

    #[test]
    fn mirar_al_centro_proyecta_al_centro() {
        let m = M4::perspectiva(0.9, 1.0, 0.1, 100.0, 0.0, 0.0) * M4::mira(v3(5.0, 5.0, 5.0), v3(1.0, 0.0, -2.0), V3::ARRIBA);
        let (q, w) = m.proyecta(v3(1.0, 0.0, -2.0));
        assert!(q.x.abs() < 1e-5 && q.y.abs() < 1e-5 && w > 0.0);
    }
}
