//! Casas inventadas. Cada una sale de la semilla de su parcela: estilo, colores, ventanas y jardín.
//! Dentro de la parcela, +z mira a la calle y el origen está en el centro.
//! Son de una o dos plantas, nunca más, y sin tinacos.

use crate::malla::*;
use crate::mates::*;
use crate::trazado::*;
use std::sync::LazyLock;

/// Algo que se dibuja repetido: lugar, giro, tamaño, tinte y momento en que aparece.
#[derive(Clone, Copy, Debug)]
pub struct Copia {
    pub p: V3,
    pub giro: f32,
    pub tam: f32,
    pub tinte: [f32; 3],
    pub orden: f32,
}

#[derive(Default)]
pub struct Barrio {
    /// Casas agrupadas por zonas, para no dibujar las que quedan fuera de la vista.
    pub zonas: Vec<Malla>,
    pub arboles: Vec<Copia>,
    pub palmeras: Vec<Copia>,
    pub autos: Vec<Copia>,
    pub matas: Vec<Copia>,
    pub flores: Vec<Copia>,
}

const MUROS: [u32; 11] = [0xf4efe4, 0xf4efe4, 0xeee2cb, 0xe6d3b1, 0xdcd9d1, 0xf1ddb2, 0xd9b592, 0xb98f6c, 0xd3dad2, 0xc3cbd0, 0xf0ebe0];
const TEJAS: [u32; 5] = [0x9c4a38, 0x934334, 0xa85c42, 0x86483a, 0xac6a4e];
const OSCURO: Pinta = pinta(0x2c2f31, 0.55, Mat::Pintura);
const CONCRETO: Pinta = pinta(0xc4bfb3, 0.9, Mat::Concreto);
const LOSA: Pinta = pinta(0xb9b8b2, 0.9, Mat::Concreto);
const MADERA: [u32; 3] = [0x9a6238, 0x7d4d2e, 0xb37a47];
const PIEDRA: [u32; 3] = [0x9b9489, 0x857d72, 0xb6ab9a];

impl Malla {
    pub fn en(&mut self, t: M4, f: impl FnOnce(&mut Malla)) {
        let antes = self.m;
        self.m = antes * t;
        f(self);
        self.m = antes;
    }
}

struct Obra<'a> {
    m: &'a mut Malla,
    az: Azar,
    /// Borde de la entrada de vehículos, ya en la calle.
    calle: f32,
}

impl Obra<'_> {
    fn vidrio(&mut self) -> Pinta {
        // De noche unas ventanas tienen luz y otras no; el color es el de la luz de adentro.
        let c = self.az.de(&[0xffc98a, 0xffd7a3, 0xffbf78, 0xffe2bd, 0xcfe0ff]);
        let luz = if self.az.si(0.58) { self.az.en(110.0, 255.0) as u8 } else { 0 };
        pinta(c, 0.08, Mat::Vidrio).con_luz(luz)
    }

    /// Ventana con marco, travesaño y repisa. `c` es el centro sobre el muro y `n` hacia dónde mira.
    fn ventana(&mut self, c: V3, n: V3, w: f32, h: f32, marco: Pinta) {
        let v = self.vidrio();
        let u = V3::ARRIBA.cross(n);
        self.m.en(M4::ejes(u, V3::ARRIBA, n, c), |m| {
            let (a, b) = (w * 0.5, h * 0.5);
            m.quad(v3(-a, -b, 0.03), v3(a, -b, 0.03), v3(a, b, 0.03), v3(-a, b, 0.03), v);
            let g = 0.07;
            for (p, q) in [
                (v3(-a - g, -b - g, 0.0), v3(-a, b + g, 0.09)),
                (v3(a, -b - g, 0.0), v3(a + g, b + g, 0.09)),
                (v3(-a, b, 0.0), v3(a, b + g, 0.09)),
                (v3(-a - 0.1, -b - g - 0.03, 0.0), v3(a + 0.1, -b, 0.14)),
            ] {
                m.caja_caras(p, q, marco, 0b011111);
            }
            let n = (w / 1.15).round() as i32;
            for i in 1..n {
                let x = -a + w * i as f32 / n as f32;
                m.caja_caras(v3(x - 0.025, -b, 0.0), v3(x + 0.025, b, 0.07), marco, 0b010011);
            }
        });
    }

    fn puerta(&mut self, c: V3, n: V3, w: f32, h: f32, hoja: Pinta, marco: Pinta) {
        let u = V3::ARRIBA.cross(n);
        self.m.en(M4::ejes(u, V3::ARRIBA, n, c), |m| {
            let a = w * 0.5;
            m.quad(v3(-a, 0.0, 0.04), v3(a, 0.0, 0.04), v3(a, h, 0.04), v3(-a, h, 0.04), hoja);
            for (p, q) in [(v3(-a - 0.08, 0.0, 0.0), v3(-a, h + 0.08, 0.1)), (v3(a, 0.0, 0.0), v3(a + 0.08, h + 0.08, 0.1)), (v3(-a, h, 0.0), v3(a, h + 0.08, 0.1))] {
                m.caja_caras(p, q, marco, 0b011111);
            }
        });
    }

    /// Losa plana con pretil, como los techos modernos.
    fn azotea(&mut self, a: V2, b: V2, y: f32, alto: f32, muro: Pinta) {
        let g = 0.17;
        self.m.quad(v3(a.x, y, b.y), v3(b.x, y, b.y), v3(b.x, y, a.y), v3(a.x, y, a.y), LOSA);
        let y1 = y + alto;
        for (p, q) in [
            (v3(a.x, y - 0.02, a.y), v3(b.x, y1, a.y + g)),
            (v3(a.x, y - 0.02, b.y - g), v3(b.x, y1, b.y)),
            (v3(a.x, y - 0.02, a.y + g), v3(a.x + g, y1, b.y - g)),
            (v3(b.x - g, y - 0.02, a.y + g), v3(b.x, y1, b.y - g)),
        ] {
            self.m.caja_caras(p, q, muro, 0b110111);
        }
    }

    fn muros(&mut self, a: V2, b: V2, y0: f32, y1: f32, k: Pinta) {
        self.m.caja_caras(v3(a.x, y0, a.y), v3(b.x, y1, b.y), k, 0b110011);
        if y0 < 0.1 {
            // Zócalo un poco más oscuro.
            let e = 0.035;
            self.m.caja_caras(v3(a.x - e, 0.0, a.y - e), v3(b.x + e, 0.22, b.y + e), k.tono(0.72), 0b110111);
        }
    }

    fn condensador(&mut self, p: V3) {
        let k = pinta(0xe3e3de, 0.5, Mat::Metal);
        self.m.caja_caras(p - v3(0.42, 0.0, 0.16), p + v3(0.42, 0.62, 0.16), k, 0b110111);
    }

    /// Entrada de concreto hasta la calle, con sus dos franjas de rodadura o losa completa.
    fn entrada(&mut self, x0: f32, x1: f32, z0: f32) {
        let z1 = self.calle;
        let y = 0.035;
        if self.az.si(0.35) {
            let w = 0.75;
            for x in [x0 + 0.35, x1 - 0.35 - w] {
                self.m.quad(v3(x, y, z1), v3(x + w, y, z1), v3(x + w, y, z0), v3(x, y, z0), CONCRETO);
            }
        } else {
            self.m.quad(v3(x0, y, z1), v3(x1, y, z1), v3(x1, y, z0), v3(x0, y, z0), CONCRETO);
        }
    }

    fn huellas(&mut self, x: f32, z0: f32) {
        let mut z = z0 + 0.5;
        while z < 9.7 {
            self.m.quad(v3(x - 0.5, 0.03, z + 0.42), v3(x + 0.5, 0.03, z + 0.42), v3(x + 0.5, 0.03, z), v3(x - 0.5, 0.03, z), CONCRETO.tono(1.06));
            z += 0.72;
        }
    }

    fn columna(&mut self, p: V3, alto: f32, k: Pinta) {
        self.m.caja_caras(p - v3(0.16, 0.0, 0.16), p + v3(0.16, alto, 0.16), k, 0b110011);
    }
}

/// Ancho de la entrada de vehículos.
const ENTRADA: f32 = 3.5;

/// ¿Hay un poste o una señal donde caería la entrada de vehículos? `s` dice de qué lado de la casa va.
fn estorba(p: &Parcela, ancho: f32, s: f32) -> bool {
    static FIJOS: LazyLock<Vec<V2>> = LazyLock::new(|| postes().iter().map(|p| p.p).chain(altos().iter().map(|a| a.0)).collect());
    let x = V3::ARRIBA.cross(p.frente.y(0.0)).xz();
    let c = p.centro + x * (s * (ancho - ENTRADA) * 0.5);
    FIJOS.iter().any(|q| {
        let d = *q - c;
        d.dot(x).abs() < ENTRADA * 0.5 + 0.35 && (0.0..p.fondo * 0.5 + ACERA + 0.5).contains(&d.dot(p.frente))
    })
}

/// Construye la casa de una parcela y anota jardín y vehículo.
pub fn casa(m: &mut Malla, p: &Parcela, b: &mut Barrio) {
    let z = p.frente.y(0.0);
    let x = V3::ARRIBA.cross(z);
    let suelo = altura(p.centro);
    // En las parcelas cortas la casa se encoge hacia la calle.
    let k = p.corto();
    m.m = M4::ejes(x, V3::ARRIBA, z * k, p.marco().y(suelo));
    m.orden = (1.0 + p.orden * 254.0) as u8;
    let mundo = m.m;
    let mut o = Obra { m, az: Azar::new(p.semilla), calle: FONDO * 0.5 + (ACERA - 0.12) / k };

    let s = if o.az.si(0.5) { 1.0f32 } else { -1.0 };
    let estilo = o.az.f();
    let muro = pinta(o.az.de(&MUROS), 0.92, Mat::Pintura);
    let marco = if o.az.si(0.6) { OSCURO } else { pinta(0xf6f5f0, 0.6, Mat::Pintura) };
    let madera = pinta(o.az.de(&MADERA), 0.6, Mat::Madera);
    let piedra = pinta(o.az.de(&PIEDRA), 0.95, Mat::Piedra);
    let teja = pinta(o.az.de(&TEJAS), 0.85, Mat::Teja);
    let borde = if o.az.si(0.5) { pinta(0xf0ece2, 0.7, Mat::Pintura) } else { pinta(0x5a3a2a, 0.7, Mat::Madera) };
    let (frente, atras) = (v3(0.0, 0.0, 1.0), v3(0.0, 0.0, -1.0));
    let (este, oeste) = (v3(1.0, 0.0, 0.0), v3(-1.0, 0.0, 0.0));
    let ancho = o.az.en(9.8, 10.9);
    let (x0, x1) = (-ancho * 0.5, ancho * 0.5);
    // Si ahí hay un poste, la entrada va del otro lado.
    let s = if estorba(p, ancho, s) { -s } else { s };
    // Franja del garaje: `g0..g1` del lado `s`.
    let gw = ENTRADA;
    let (g0, g1) = if s > 0.0 { (x1 - gw, x1) } else { (x0, x0 + gw) };
    // El resto de la fachada.
    let (f0, f1) = if s > 0.0 { (x0, x1 - gw) } else { (x0 + gw, x1) };
    let fc = (f0 + f1) * 0.5;
    let garaje_z;

    if estilo < 0.42 {
        // ------------------------------------------------ tradicional, un nivel, teja
        let zf = 4.6;
        let zb = zf - o.az.en(10.5, 12.6);
        let h = 2.95;
        o.muros(v2(x0, zb), v2(x1, zf), 0.0, h, muro);
        o.m.techo_4(v2(x0, zb), v2(x1, zf), h, 0.42, 0.65, teja, borde);
        // Corredor con columnas frente a la sala.
        let zp = zf + 1.75;
        o.m.quad(v3(f0, 0.12, zp + 0.1), v3(f1, 0.12, zp + 0.1), v3(f1, 0.12, zf), v3(f0, 0.12, zf), pinta(0xc99a78, 0.7, Mat::Piedra));
        o.m.caja_caras(v3(f0, 0.0, zf), v3(f1, 0.12, zp + 0.1), CONCRETO, 0b010011);
        let n = 3;
        for i in 0..n {
            let x = mezcla(f0 + 0.25, f1 - 0.25, i as f32 / (n - 1) as f32);
            o.columna(v3(x, 0.1, zp - 0.1), h - 0.45, muro.tono(1.04));
        }
        o.m.caja(v3(f0, h - 0.4, zp - 0.24), v3(f1, h - 0.12, zp + 0.04), muro.tono(1.04));
        // Faldón de teja del corredor.
        let (y0, y1) = (h - 0.14, h + 0.62);
        o.m.quad(v3(f0 - 0.3, y0, zp + 0.5), v3(f1 + 0.3, y0, zp + 0.5), v3(f1 + 0.3, y1, zf + 0.2), v3(f0 - 0.3, y1, zf + 0.2), teja);
        o.m.quad(v3(f0 - 0.3, y0 - 0.16, zp + 0.5), v3(f1 + 0.3, y0 - 0.16, zp + 0.5), v3(f1 + 0.3, y0, zp + 0.5), v3(f0 - 0.3, y0, zp + 0.5), borde);
        o.m.quad(v3(f1 + 0.3, y0 - 0.16, zp + 0.5), v3(f0 - 0.3, y0 - 0.16, zp + 0.5), v3(f0 - 0.3, y0 - 0.1, zf), v3(f1 + 0.3, y0 - 0.1, zf), borde);
        o.puerta(v3(fc - s * 0.3, 0.12, zf), frente, 1.0, 2.15, madera, marco);
        o.ventana(v3(fc - s * 2.0, 1.55, zf), frente, 1.5, 1.35, marco);
        if f1 - f0 > 5.6 {
            o.ventana(v3(fc + s * 1.75, 1.55, zf), frente, 1.3, 1.35, marco);
        }
        // Garaje techado al frente.
        garaje_z = zf + 0.4;
        let zg = zf + 3.4;
        o.columna(v3(if s > 0.0 { g1 - 0.25 } else { g0 + 0.25 }, 0.0, zg - 0.3), h - 0.2, muro.tono(1.04));
        o.columna(v3(if s > 0.0 { g0 + 0.2 } else { g1 - 0.2 }, 0.0, zg - 0.3), h - 0.2, muro.tono(1.04));
        o.m.techo_4(v2(g0 - 0.1, zf - 0.8), v2(g1 + 0.1, zg), h - 0.05, 0.40, 0.35, teja, borde);
        o.ventana(v3((g0 + g1) * 0.5, 1.5, zf), frente, 1.4, 1.2, marco);
        for z in [zb + 2.2, zb + 6.2] {
            o.ventana(v3(x1, 1.6, z), este, 1.2, 1.1, marco);
            o.ventana(v3(x0, 1.6, z + 0.6), oeste, 1.2, 1.1, marco);
        }
        o.ventana(v3(-2.2, 1.6, zb), atras, 1.6, 1.1, marco);
        o.ventana(v3(2.4, 1.6, zb), atras, 1.2, 1.1, marco);
        o.condensador(v3(x1 + 0.3, 0.1, zb + 4.4));
    } else if estilo < 0.76 {
        // ------------------------------------------------ moderna, dos niveles
        let zf = 3.7;
        let zb = zf - o.az.en(10.5, 12.2);
        let (h1, h2) = (3.05, 6.1);
        let muro2 = if o.az.si(0.5) { muro } else { pinta(o.az.de(&[0xf4efe4, 0xd8d5cd, 0x8d8f8e, 0xb98f6c, 0x5d6163]), 0.92, Mat::Pintura) };
        o.muros(v2(x0, zb), v2(x1, zf), 0.0, h1, muro);
        o.azotea(v2(x0, zb), v2(x1, zf), h1, 0.42, muro);
        // Volumen de arriba, volado sobre el garaje.
        let vuelo = o.az.en(1.7, 2.6);
        let (u0, u1) = if s > 0.0 { (x1 - 7.4, x1 - 0.15) } else { (x0 + 0.15, x0 + 7.4) };
        let zu = zf + vuelo;
        let zub = zb + o.az.en(0.8, 2.2);
        o.muros(v2(u0, zub), v2(u1, zu), h1 + 0.02, h2, muro2);
        o.m.quad(v3(u0, h1 + 0.02, zf), v3(u1, h1 + 0.02, zf), v3(u1, h1 + 0.02, zu), v3(u0, h1 + 0.02, zu), muro2.tono(0.95));
        o.azotea(v2(u0, zub), v2(u1, zu), h2, 0.45, muro2);
        // Marco que sobresale alrededor del ventanal.
        let uc = (u0 + u1) * 0.5;
        let g = 0.16;
        for (a, b2) in [
            (v3(uc - 2.5, h1 + 0.55, zu), v3(uc - 2.5 + g, h2 - 0.35, zu + 0.42)),
            (v3(uc + 2.5 - g, h1 + 0.55, zu), v3(uc + 2.5, h2 - 0.35, zu + 0.42)),
            (v3(uc - 2.5, h2 - 0.35 - g, zu), v3(uc + 2.5, h2 - 0.35, zu + 0.42)),
            (v3(uc - 2.5, h1 + 0.55, zu), v3(uc + 2.5, h1 + 0.55 + g, zu + 0.42)),
        ] {
            o.m.caja(a, b2, OSCURO);
        }
        o.ventana(v3(uc - 0.9, h1 + 1.62, zu), frente, 2.4, 1.62, OSCURO);
        o.m.quad(
            v3(uc + 0.55, h1 + 0.71, zu + 0.03),
            v3(uc + 2.34, h1 + 0.71, zu + 0.03),
            v3(uc + 2.34, h2 - 0.51, zu + 0.03),
            v3(uc + 0.55, h2 - 0.51, zu + 0.03),
            madera,
        );
        // Paño de piedra y puerta.
        let xp = fc - s * 0.9;
        o.m.caja_caras(v3(xp - 1.5, 0.0, zf), v3(xp - 0.75, h1 + 0.95, zf + 0.28), piedra, 0b110111);
        o.puerta(v3(xp, 0.05, zf), frente, 1.15, 2.35, madera, OSCURO);
        o.ventana(v3(xp + s.signum() * -0.1 + 2.0, 1.5, zf), frente, 1.9, 1.9, OSCURO);
        // Columna delgada del garaje.
        let xc = if s > 0.0 { g1 - 0.32 } else { g0 + 0.32 };
        o.m.caja_caras(v3(xc - 0.13, 0.0, zu - 0.42), v3(xc + 0.13, h1 + 0.02, zu - 0.16), OSCURO, 0b110011);
        garaje_z = zf + 0.2;
        o.m.quad(
            v3(g0 + 0.3, 0.02, zf + 0.03),
            v3(g1 - 0.3, 0.02, zf + 0.03),
            v3(g1 - 0.3, 2.4, zf + 0.03),
            v3(g0 + 0.3, 2.4, zf + 0.03),
            pinta(0x6b6e6e, 0.5, Mat::Lamina),
        );
        for (yy, z0) in [(1.6, zb + 2.5), (h1 + 1.55, zub + 2.0), (h1 + 1.55, zub + 5.2)] {
            o.ventana(v3(if yy > h1 { u1 } else { x1 }, yy, z0), este, 1.3, 1.15, OSCURO);
            o.ventana(v3(if yy > h1 { u0 } else { x0 }, yy, z0 + 0.8), oeste, 1.3, 1.15, OSCURO);
        }
        o.ventana(v3(uc, h1 + 1.5, zub), atras, 2.2, 1.3, OSCURO);
        o.ventana(v3(-1.5, 1.5, zb), atras, 2.4, 1.9, OSCURO);
        // Baranda de vidrio en la terraza que queda libre.
        if u1 - u0 < ancho - 2.0 {
            let (b0, b1) = if s > 0.0 { (x0 + 0.1, u0) } else { (u1, x1 - 0.1) };
            let k = pinta(0xbfd6d2, 0.08, Mat::Vidrio);
            o.m.quad(v3(b0, h1 + 0.42, zf - 0.08), v3(b1, h1 + 0.42, zf - 0.08), v3(b1, h1 + 1.0, zf - 0.08), v3(b0, h1 + 1.0, zf - 0.08), k);
            o.m.caja(v3(b0, h1 + 1.0, zf - 0.12), v3(b1, h1 + 1.05, zf - 0.04), OSCURO);
        }
        // Este sorteo ya no decide nada: se queda para que los jardines no cambien.
        o.az.f();
        o.condensador(v3(uc - s * 1.2, h2 + 0.02, zub + 1.4));
    } else if estilo < 0.90 {
        // ------------------------------------------------ moderna, un nivel, techo inclinado
        let zf = 4.4;
        let zb = zf - o.az.en(10.5, 12.4);
        let (h, sube) = (2.9, 0.95);
        o.muros(v2(x0, zb), v2(x1, zf), 0.0, h, muro);
        // Muros que suben hasta la losa inclinada (más alta al frente).
        o.m.quad(v3(x0, h, zf), v3(x1, h, zf), v3(x1, h + sube, zf), v3(x0, h + sube, zf), muro);
        o.m.triangulo(v3(x1, h, zf), v3(x1, h, zb), v3(x1, h + sube, zf), muro);
        o.m.triangulo(v3(x0, h, zb), v3(x0, h, zf), v3(x0, h + sube, zf), muro);
        let (a, d) = (0.85, 0.24);
        let pend = sube / (zf - zb);
        let y = |z: f32| h + (z - zb) * pend;
        let (z0, z1) = (zb - 0.5, zf + a);
        let lam = pinta(0xc7cbca, 0.45, Mat::Lamina);
        let (l, r) = (x0 - 0.4, x1 + 0.4);
        o.m.quad(v3(l, y(z1) + d, z1), v3(r, y(z1) + d, z1), v3(r, y(z0) + d, z0), v3(l, y(z0) + d, z0), lam);
        o.m.quad(v3(l, y(z0), z0), v3(r, y(z0), z0), v3(r, y(z1), z1), v3(l, y(z1), z1), pinta(0xe9e4d8, 0.8, Mat::Pintura));
        o.m.quad(v3(l, y(z1), z1), v3(r, y(z1), z1), v3(r, y(z1) + d, z1), v3(l, y(z1) + d, z1), OSCURO);
        o.m.quad(v3(r, y(z0), z0), v3(l, y(z0), z0), v3(l, y(z0) + d, z0), v3(r, y(z0) + d, z0), OSCURO);
        o.m.quad(v3(r, y(z1), z1), v3(r, y(z0), z0), v3(r, y(z0) + d, z0), v3(r, y(z1) + d, z1), OSCURO);
        o.m.quad(v3(l, y(z0), z0), v3(l, y(z1), z1), v3(l, y(z1) + d, z1), v3(l, y(z0) + d, z0), OSCURO);
        // Fachada: ventanal, puerta y paño de madera.
        o.ventana(v3(fc - s * 1.35, 1.75, zf), frente, 2.7, 2.3, OSCURO);
        o.puerta(v3(fc + s * 1.3, 0.05, zf), frente, 1.1, 2.3, madera, OSCURO);
        o.m.caja_caras(v3(fc + s * 2.4 - 0.45, 0.0, zf), v3(fc + s * 2.4 + 0.45, h + sube, zf + 0.2), piedra, 0b110011);
        // Cochera de losa con columnas de metal.
        garaje_z = zf;
        let zg = zf + 3.6;
        o.m.caja(v3(g0 - 0.2, 2.75, zf), v3(g1 + 0.2, 2.95, zg), OSCURO);
        o.m.quad(v3(g0 + 0.2, 0.02, zf + 0.03), v3(g1 - 0.2, 0.02, zf + 0.03), v3(g1 - 0.2, 2.4, zf + 0.03), v3(g0 + 0.2, 2.4, zf + 0.03), madera);
        for x in [g0 + 0.1, g1 - 0.1] {
            o.m.caja_caras(v3(x - 0.06, 0.0, zg - 0.3), v3(x + 0.06, 2.75, zg - 0.18), OSCURO, 0b110011);
        }
        for z in [zb + 2.0, zb + 6.0] {
            o.ventana(v3(x1, 1.6, z), este, 1.6, 1.0, OSCURO);
            o.ventana(v3(x0, 1.6, z), oeste, 1.6, 1.0, OSCURO);
        }
        o.ventana(v3(0.0, 1.5, zb), atras, 2.6, 1.6, OSCURO);
    } else if estilo < 0.955 {
        // ------------------------------------------------ dos niveles con teja
        let zf = 4.0;
        let zb = zf - o.az.en(9.4, 11.0);
        let (h1, h2) = (3.0, 5.9);
        o.muros(v2(x0, zb), v2(x1, zf), 0.0, h1, muro);
        let (u0, u1) = if s > 0.0 { (x0, x1 - 2.9) } else { (x0 + 2.9, x1) };
        o.muros(v2(u0, zb), v2(u1, zf), h1, h2, muro);
        o.m.techo_4(v2(u0, zb), v2(u1, zf), h2, 0.46, 0.7, teja, borde);
        o.m.techo_4(v2(g0 - 0.05, zb), v2(g1 + 0.05, zf + 2.9), h1, 0.38, 0.4, teja, borde);
        let xe = if s > 0.0 { g1 - 0.25 } else { g0 + 0.25 };
        let xi = if s > 0.0 { g0 + 0.2 } else { g1 - 0.2 };
        for x in [xe, xi] {
            o.columna(v3(x, 0.0, zf + 2.6), h1, muro.tono(1.04));
        }
        // Balcón.
        o.m.caja(v3(fc - 1.7, h1 - 0.1, zf), v3(fc + 1.7, h1 + 0.08, zf + 1.15), pinta(0xe9e2d2, 0.8, Mat::Pintura));
        for i in 0..=14 {
            let x = fc - 1.62 + i as f32 * 3.24 / 14.0;
            o.m.caja_caras(v3(x - 0.02, h1 + 0.08, zf + 1.05), v3(x + 0.02, h1 + 0.95, zf + 1.09), OSCURO, 0b110011);
        }
        o.m.caja(v3(fc - 1.68, h1 + 0.95, zf + 1.02), v3(fc + 1.68, h1 + 1.01, zf + 1.12), OSCURO);
        o.puerta(v3(fc, h1 + 0.08, zf), frente, 1.7, 2.15, pinta(0xffd7a3, 0.08, Mat::Vidrio).con_luz(190), marco);
        o.puerta(v3(fc, 0.05, zf), frente, 1.1, 2.25, madera, marco);
        for d in [-2.4f32, 2.4] {
            if fc + d > f0 + 0.7 && fc + d < f1 - 0.7 {
                o.ventana(v3(fc + d, 1.55, zf), frente, 1.3, 1.3, marco);
                o.ventana(v3(fc + d, h1 + 1.55, zf), frente, 1.2, 1.3, marco);
            }
        }
        for z in [zb + 2.2, zb + 5.8] {
            for (y, a, b2) in [(1.6, x0, x1), (h1 + 1.5, u0, u1)] {
                o.ventana(v3(b2, y, z), este, 1.2, 1.15, marco);
                o.ventana(v3(a, y, z), oeste, 1.2, 1.15, marco);
            }
        }
        o.ventana(v3((u0 + u1) * 0.5, h1 + 1.5, zb), atras, 1.8, 1.2, marco);
        garaje_z = zf + 0.2;
    } else {
        // ------------------------------------------------ en obra
        let zf = 4.0;
        let zb = zf - 10.5;
        let bloque = pinta(0xa7a49c, 1.0, Mat::Bloque);
        let g = 0.18;
        let hueco = pinta(0x34322e, 1.0, Mat::Mate);
        let alto = o.az.en(1.6, 2.9);
        for (a, b2) in [
            (v3(x0, 0.0, zb), v3(x1, alto, zb + g)),
            (v3(x0, 0.0, zb), v3(x0 + g, alto, zf)),
            (v3(x1 - g, 0.0, zb), v3(x1, alto * 0.8, zf)),
            (v3(0.4, 0.0, zb), v3(0.4 + g, alto, zf)),
        ] {
            o.m.caja_caras(a, b2, bloque, 0b110111);
        }
        for (a, b2) in [(x0, -2.2), (-0.8, 0.6), (2.6, x1)] {
            o.m.caja_caras(v3(a, 0.0, zf - g), v3(b2, alto, zf), bloque, 0b110111);
        }
        o.m.quad(v3(x0, 0.05, zf), v3(x1, 0.05, zf), v3(x1, 0.05, zb), v3(x0, 0.05, zb), CONCRETO.tono(0.82));
        o.m.quad(v3(-2.2, 0.06, zf - 0.02), v3(-0.8, 0.06, zf - 0.02), v3(-0.8, 0.07, zf - 0.8), v3(-2.2, 0.07, zf - 0.8), hueco);
        // Castillos con las varillas de fuera.
        let varilla = pinta(0x7a4a30, 0.7, Mat::Metal);
        for x in [x0 + 0.1, 0.49, x1 - 0.1] {
            for z in [zb + 0.1, (zb + zf) * 0.5, zf - 0.1] {
                o.m.caja_caras(v3(x - 0.13, 0.0, z - 0.13), v3(x + 0.13, 3.0, z + 0.13), CONCRETO.tono(0.9), 0b110111);
                for (dx, dz) in [(-0.08, -0.08), (0.08, -0.08), (-0.08, 0.08), (0.08, 0.08)] {
                    o.m.caja_caras(v3(x + dx - 0.012, 3.0, z + dz - 0.012), v3(x + dx + 0.012, 3.7, z + dz + 0.012), varilla, 0b110011);
                }
            }
        }
        // Arena y grava.
        o.m.torno(v3(s * 2.8, -0.02, 7.0), &[(1.7, 0.0), (1.2, 0.42), (0.6, 0.85), (0.0, 1.0)], 14, pinta(0xcdb98f, 1.0, Mat::Tierra));
        o.m.torno(v3(s * 0.4, -0.02, 7.6), &[(1.2, 0.0), (0.8, 0.35), (0.3, 0.62), (0.0, 0.68)], 12, pinta(0x9b9a94, 1.0, Mat::Tierra));
        return;
    }

    // ---------------------------------------------------- jardín
    o.entrada(g0, g1, garaje_z);
    if estilo >= 0.42 {
        o.huellas(fc, 4.6);
    } else {
        o.huellas(fc - s * 0.3, 6.6);
    }
    for _ in 0..o.az.n(4) + 2 {
        let r = o.az.en(0.3, 0.62);
        let x = o.az.en(f0 + 0.6, f1 - 0.4);
        if (x - fc).abs() < 1.3 {
            continue;
        }
        let z = o.az.en(7.0, 9.2);
        let k = o.az.en(0.8, 1.15);
        let c = Copia { p: mundo.punto(v3(x, -0.03, z)), giro: o.az.en(0.0, TAU), tam: r * 2.0, tinte: [k * o.az.en(0.9, 1.2), k, k * 0.8], orden: p.orden };
        if o.az.si(0.35) {
            let t = o.az.de(&[[1.0, 0.24, 0.12], [1.0, 0.55, 0.10], [0.95, 0.18, 0.40], [0.98, 0.95, 0.90], [0.75, 0.40, 0.92]]);
            b.flores.push(Copia { tinte: t, tam: r * 1.8, ..c });
        } else {
            b.matas.push(c);
        }
    }
    if o.az.si(0.3) {
        let zs = 9.55;
        let (a, b2) = if s > 0.0 { (f0, fc - 0.9) } else { (fc + 0.9, f1) };
        let n = ((b2 - a) / 0.5).max(1.0) as i32;
        for i in 0..n {
            let q = v3(a + (b2 - a) * (i as f32 + 0.5) / n as f32, -0.05, zs);
            b.matas.push(Copia { p: mundo.punto(q), giro: o.az.en(0.0, TAU), tam: o.az.en(0.82, 1.0), tinte: [0.85, 0.98, 0.72], orden: p.orden });
        }
    }
    let tinte = |az: &mut Azar| {
        let k = az.en(0.82, 1.12);
        [k * az.en(0.9, 1.14), k, k * az.en(0.8, 1.05)]
    };
    if o.az.si(0.62) {
        let q = v3(if s > 0.0 { f0 + 1.3 } else { f1 - 1.3 }, 0.0, o.az.en(7.4, 8.8));
        let t = tinte(&mut o.az);
        let c = Copia { p: mundo.punto(q), giro: o.az.en(0.0, TAU), tam: o.az.en(0.55, 0.95), tinte: t, orden: p.orden };
        if o.az.si(0.2) {
            b.palmeras.push(Copia { tam: o.az.en(0.55, 0.85), ..c });
        } else {
            b.arboles.push(c);
        }
    }
    if o.az.si(0.45) {
        let q = v3(o.az.en(-4.5, 4.5), 0.0, -9.0);
        let t = tinte(&mut o.az);
        b.arboles.push(Copia { p: mundo.punto(q), giro: o.az.en(0.0, TAU), tam: o.az.en(0.7, 1.1), tinte: t, orden: p.orden });
    }
    if o.az.si(0.42) {
        let q = v3((g0 + g1) * 0.5, 0.04, garaje_z + 2.9);
        let col = o.az.de(&[[0.86, 0.87, 0.88], [0.80, 0.80, 0.79], [0.10, 0.11, 0.12], [0.32, 0.34, 0.36], [0.55, 0.09, 0.08], [0.10, 0.18, 0.34], [0.62, 0.60, 0.55]]);
        let giro = (-p.frente.y).atan2(p.frente.x) + if o.az.si(0.5) { PI } else { 0.0 };
        b.autos.push(Copia { p: mundo.punto(q), giro, tam: 1.0, tinte: col, orden: p.orden });
    }
}

/// En las parcelas con un árbol grande, y en las dos pegadas al pórtico, no se construye.
pub fn habitable(p: &Parcela) -> bool {
    ARBOLES.iter().all(|(c, _)| (*c - p.centro).len() > 9.0) && (p.centro - PORTICO).len() > 24.0
}

/// Todo el barrio: casas por zonas de 90 m, ordenadas para que las que aparecen primero queden primero.
pub fn barrio() -> Barrio {
    let mut b = Barrio::default();
    let mut lotes = parcelas().to_vec();
    lotes.retain(habitable);
    lotes.sort_by(|a, c| a.orden.total_cmp(&c.orden));
    let mut zonas: std::collections::BTreeMap<(i32, i32), Malla> = Default::default();
    for p in &lotes {
        let clave = ((p.centro.x / 90.0).floor() as i32, (p.centro.y / 90.0).floor() as i32);
        let m = zonas.entry(clave).or_default();
        casa(m, p, &mut b);
    }
    b.zonas = zonas.into_values().collect();
    b
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn barrio_completo_y_dentro_de_presupuesto() {
        let b = barrio();
        let v: usize = b.zonas.iter().map(|m| m.v.len()).sum();
        let i: usize = b.zonas.iter().map(|m| m.i.len()).sum();
        println!("zonas {} vértices {v} triángulos {} árboles {} palmeras {} autos {}", b.zonas.len(), i / 3, b.arboles.len(), b.palmeras.len(), b.autos.len());
        assert!(v > 60_000 && v < 600_000, "{v}");
        for m in &b.zonas {
            assert!(m.i.iter().all(|i| (*i as usize) < m.v.len()));
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite()) && v.p[1] > -0.5 && v.p[1] < 12.0));
        }
    }

    /// Ningún poste ni señal queda en medio de una entrada de vehículos.
    #[test]
    fn las_entradas_quedan_libres_de_postes() {
        let fijos: Vec<V2> = postes().iter().map(|p| p.p).chain(altos().iter().map(|a| a.0)).collect();
        let mut tapadas = Vec::new();
        for z in &barrio().zonas {
            for t in z.i.chunks(3) {
                let p = [0, 1, 2].map(|k| z.v[t[k] as usize].p);
                // Las losas de la entrada van a ras del suelo y cruzan la franja verde.
                if p.iter().any(|p| p[1] > 0.06 || p[1] < 0.02) {
                    continue;
                }
                let q = p.map(|p| v2(p[0], p[2]));
                for f in &fijos {
                    if (q[0] - *f).len() < 30.0 && dentro(*f, &q) {
                        tapadas.push(*f);
                    }
                }
            }
        }
        assert!(tapadas.is_empty(), "postes en una entrada: {tapadas:?}");
    }

    #[test]
    fn ninguna_casa_invade_la_calle_ni_el_muro() {
        for m in barrio().zonas {
            for v in m.v {
                let p = v2(v.p[0], v.p[2]);
                if v.p[1] > 0.5 {
                    assert!(dist_calle(p) > 1.0, "{:?}", v.p);
                    assert!(dist_poli(p, &CONTORNO) < -0.2, "una casa toca el muro: {:?}", v.p);
                }
            }
        }
    }

    /// Dos plantas es lo máximo: sobre la segunda solo va el techo, y nada más encima.
    #[test]
    fn ninguna_casa_pasa_de_dos_plantas() {
        let (mut alta, mut ventana) = (0.0f32, 0.0f32);
        for p in parcelas().iter().filter(|p| habitable(p)) {
            let mut m = Malla::new();
            casa(&mut m, p, &mut Barrio::default());
            let suelo = altura(p.centro);
            for v in &m.v {
                alta = alta.max(v.p[1] - suelo);
                if v.m[0] == Mat::Vidrio as u8 {
                    ventana = ventana.max(v.p[1] - suelo);
                }
            }
        }
        println!("la casa más alta mide {alta:.2} m; la ventana más alta llega a {ventana:.2} m");
        assert!(ventana < 6.1, "hay una ventana a {ventana} m: sería una tercera planta");
        assert!(alta < 8.1, "una casa mide {alta} m");
    }
}
