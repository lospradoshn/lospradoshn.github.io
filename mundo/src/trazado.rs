//! El trazado: calles, parque, árboles grandes y parcelas.
//!
//! Las calles siguen la forma que se ve en los mapas públicos, redondeada a unos metros.
//! Las parcelas se reparten con una regla (12 × 20 m a lo largo de cada calle) y las casas salen
//! de un dado: ninguna corresponde a una vivienda real. No hay números de lote, muros ni nada de seguridad.
//! El origen (0, 0) está en la avenida central.

use crate::mates::*;

/// Ancho de la franja verde y de la acera, medidos desde el borde de la calle.
pub const FRANJA: f32 = 1.05;
pub const ACERA: f32 = 2.35;

/// Cuadro que cubre el mapa del suelo: esquina y lado en metros.
pub const MAPA_X: f32 = -270.0;
pub const MAPA_Z: f32 = -300.0;
pub const MAPA_LADO: f32 = 640.0;

#[derive(Clone, Copy, Debug)]
pub struct Tramo {
    pub a: V2,
    pub b: V2,
    /// Mitad del ancho de la calzada.
    pub m: f32,
}

const fn t(ax: f32, az: f32, bx: f32, bz: f32, m: f32) -> Tramo {
    Tramo { a: v2(ax, az), b: v2(bx, bz), m }
}

pub const AVENIDA: Tramo = t(-9.6, -171.0, 6.4, 164.0, 6.0);

/// Calles interiores.
pub const CALLES: [Tramo; 16] = [
    AVENIDA,
    t(6.4, 164.0, 8.5, 206.0, 6.4),        // salida al bulevar
    t(-123.7, -203.0, -160.5, 143.0, 3.6), // oeste
    t(-123.7, -203.0, 132.0, -124.0, 3.6), // norte
    t(-127.9, -163.5, -7.0, -91.0, 3.6),
    t(-134.0, -106.0, -4.5, -34.0, 3.6),
    t(-140.3, -47.0, -1.2, 28.5, 3.6),
    t(-146.2, 8.5, 2.0, 92.0, 3.6),
    t(-152.2, 65.0, -45.0, 131.5, 3.6),
    t(-157.4, 117.0, 4.8, 138.0, 3.6), // sur, lado oeste
    t(-4.8, -89.0, 178.5, 21.5, 3.6),
    t(-1.4, -23.0, 163.5, 71.0, 3.6),
    t(1.8, 38.5, 141.5, 121.0, 3.6),
    t(4.8, 133.0, 122.5, 168.0, 3.6),  // sur, lado este
    t(178.5, 21.5, 122.5, 168.0, 3.6), // este
    t(44.9, -151.0, 47.4, -57.5, 3.6),
];
/// Última calle interior: va aparte solo para que la tabla anterior quede en potencia de dos.
pub const CALLE_PARQUE: Tramo = t(96.8, -134.9, 101.2, -25.0, 3.6);

/// Bulevar y carretera que pasan por fuera.
pub const VIAS: [Tramo; 11] = [
    t(-424.0, 97.0, -289.0, 166.0, 11.0),
    t(-289.0, 166.0, -186.0, 194.0, 11.0),
    t(-186.0, 194.0, -84.0, 203.5, 11.0),
    t(-84.0, 203.5, 8.0, 210.0, 11.0),
    t(8.0, 210.0, 84.0, 232.0, 11.0),
    t(84.0, 232.0, 172.0, 266.0, 11.0),
    t(172.0, 266.0, 262.0, 302.0, 11.0),
    t(296.0, -330.0, 313.0, -220.0, 5.2),
    t(313.0, -220.0, 338.0, 20.0, 5.2),
    t(338.0, 20.0, 331.0, 128.0, 5.2),
    t(331.0, 128.0, 226.0, 372.0, 5.2),
];

/// Contorno del terreno, solo para saber hasta dónde llega el césped cuidado. No se dibuja.
pub const CONTORNO: [V2; 7] = [v2(-153.0, -212.0), v2(258.0, -112.0), v2(166.0, 143.0), v2(143.0, 211.0), v2(24.0, 180.0), v2(-10.0, 174.0), v2(-189.0, 144.0)];

// ---------------------------------------------------------------- parque principal

pub const ARBOL: V2 = v2(190.0, -11.0);
pub const PLAZOLETA: V2 = v2(206.5, -27.5);
pub const PLAZOLETA_R: f32 = 4.6;
pub const CIRCULO: V2 = v2(196.5, -73.0);
pub const CIRCULO_R: f32 = 16.5;
pub const KIOSCO: V2 = v2(157.5, -44.5);
pub const PABELLON: V2 = v2(164.0, -114.0);
pub const JARDINERA: V2 = v2(240.0, -102.0);
/// Radio y altura de cada grada del anfiteatro, del más bajo al más alto.
pub const GRADAS: [(f32, f32); 3] = [(8.2, 0.42), (9.7, 0.84), (11.2, 1.26)];
/// Media abertura de las gradas, en radianes, alrededor de la dirección plazoleta → árbol.
pub const GRADAS_ABRE: f32 = 1.05;

/// Senderos de concreto del parque (medio ancho incluido en `SENDERO_M`).
pub const SENDERO_M: f32 = 0.95;
pub const SENDEROS: [(V2, V2); 14] = [
    // de la calle al kiosco y al círculo
    (v2(113.0, -30.5), v2(124.0, -35.0)),
    (v2(124.0, -35.0), v2(137.0, -37.5)),
    (v2(137.0, -37.5), v2(150.0, -45.5)),
    (v2(150.0, -45.5), v2(162.0, -56.0)),
    (v2(162.0, -56.0), v2(172.0, -61.0)),
    (v2(172.0, -61.0), v2(182.0, -65.5)),
    // del círculo al pabellón
    (v2(188.0, -87.5), v2(182.0, -95.0)),
    (v2(182.0, -95.0), v2(176.0, -100.0)),
    (v2(176.0, -100.0), v2(169.5, -108.0)),
    // del círculo a la plazoleta
    (v2(201.5, -57.0), v2(205.5, -48.0)),
    (v2(205.5, -48.0), v2(206.8, -40.0)),
    (v2(206.8, -40.0), v2(206.5, -31.0)),
    // parque pequeño junto a la avenida
    (v2(12.0, 107.0), v2(24.0, 101.0)),
    (v2(24.0, 101.0), v2(39.0, 108.0)),
];

/// Zonas verdes que no se reparten en parcelas.
pub const PARQUE: [V2; 9] =
    [v2(129.0, -124.0), v2(258.0, -112.0), v2(196.0, 58.0), v2(186.0, 26.0), v2(172.0, 6.0), v2(154.0, -8.0), v2(140.0, -14.0), v2(112.0, -33.0), v2(129.0, -58.0)];
/// Parques pequeños: centro y radio.
pub const PARQUES_CHICOS: [(V2, f32); 6] =
    [(v2(-69.0, 81.0), 13.0), (v2(25.0, 103.0), 19.0), (v2(130.0, 124.0), 12.0), (v2(17.0, -32.0), 10.0), (v2(-168.0, -14.0), 21.0), (v2(-46.0, -47.0), 9.0)];

/// Árboles grandes que ya se ven en la imagen satelital: lugar y radio de la copa.
pub const ARBOLES: [(V2, f32); 8] = [
    (v2(-69.2, 81.4), 11.0),
    (v2(26.0, 97.5), 11.5),
    (v2(31.0, 152.0), 15.0),
    (v2(-34.0, 160.0), 13.5),
    (v2(131.0, 125.0), 11.0),
    (v2(-167.9, -9.6), 12.0),
    (v2(-125.6, 172.0), 13.0),
    (v2(212.0, 118.0), 14.0),
];

/// Pórtico de entrada.
pub const PORTICO: V2 = v2(6.6, 168.0);

/// Jardineras del bulevar de entrada: dos extremos y medio ancho.
pub const JARDINERAS_AVENIDA: [(V2, V2, f32); 3] = [(v2(4.7, 126.0), v2(4.1, 114.0), 1.1), (v2(3.3, 98.0), v2(2.7, 84.0), 1.1), (v2(7.5, 184.0), v2(8.1, 196.0), 1.9)];

// ---------------------------------------------------------------- distancias

pub fn calles() -> impl Iterator<Item = &'static Tramo> {
    CALLES.iter().chain(std::iter::once(&CALLE_PARQUE))
}

/// Radio con que se redondean las esquinas de las manzanas.
pub const ESQUINA: f32 = 6.5;

/// Distancia al borde de la calzada interior más cercana: negativa dentro de la calle.
pub fn dist_calle(p: V2) -> f32 {
    calles().fold(1e6, |d, s| smin(d, dist_seg(p, s.a, s.b) - s.m, ESQUINA))
}

pub fn dist_via(p: V2) -> f32 {
    VIAS.iter().fold(1e6, |d, s| d.min(dist_seg(p, s.a, s.b) - s.m))
}

/// Distancia al borde de los senderos del parque: negativa sobre el sendero.
pub fn dist_sendero(p: V2) -> f32 {
    let mut d = SENDEROS.iter().fold(1e6f32, |d, (a, b)| smin(d, dist_seg(p, *a, *b) - SENDERO_M, 1.6));
    d = smin(d, ((p - CIRCULO).len() - CIRCULO_R).abs() - 1.05, 1.6);
    d = smin(d, (p - PLAZOLETA).len() - PLAZOLETA_R, 1.2);
    d
}

pub fn dentro(p: V2, poli: &[V2]) -> bool {
    let mut c = false;
    let mut j = poli.len() - 1;
    for i in 0..poli.len() {
        let (a, b) = (poli[i], poli[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            c = !c;
        }
        j = i;
    }
    c
}

/// Distancia con signo a un polígono: negativa adentro.
pub fn dist_poli(p: V2, poli: &[V2]) -> f32 {
    let mut d = f32::MAX;
    let mut j = poli.len() - 1;
    for i in 0..poli.len() {
        d = d.min(dist_seg(p, poli[i], poli[j]));
        j = i;
    }
    if dentro(p, poli) { -d } else { d }
}

pub fn en_parque(p: V2) -> bool {
    dentro(p, &PARQUE) || PARQUES_CHICOS.iter().any(|(c, r)| (p - *c).len() < *r)
}

/// Dirección que mira de la plazoleta hacia el árbol.
pub fn eje_gradas() -> V2 {
    (ARBOL - PLAZOLETA).norm()
}

/// Altura del suelo. Todo es plano, menos la loma del árbol grande.
pub fn altura(p: V2) -> f32 {
    let q = p - PLAZOLETA;
    let r = q.len();
    if r > 46.0 {
        return 0.0;
    }
    // Detrás de la última grada el terreno queda a su nivel y baja suave hacia todos lados.
    let alto = GRADAS[2].1 - 0.04;
    let e = eje_gradas();
    let ang = (q.cruz(e)).atan2(q.dot(e)).abs();
    let lados = 1.0 - suave(GRADAS_ABRE * 0.80, GRADAS_ABRE * 1.75, ang);
    let frente = suave(GRADAS[2].0 + 0.2, GRADAS[2].0 + 1.1, r);
    let costado = suave(6.5, 16.0, r) * (1.0 - suave(GRADAS_ABRE * 0.98, GRADAS_ABRE * 1.06, ang)) * frente
        + suave(6.5, 15.0, r) * suave(GRADAS_ABRE * 0.98, GRADAS_ABRE * 1.12, ang);
    let lejos = 1.0 - suave(11.0, 27.0, (p - (ARBOL - e * 4.0)).len());
    alto * lados * costado.min(1.0) * lejos
}

// ---------------------------------------------------------------- parcelas

#[derive(Clone, Copy, Debug)]
pub struct Parcela {
    pub centro: V2,
    /// Hacia dónde está la calle (unitario).
    pub frente: V2,
    pub ancho: f32,
    pub fondo: f32,
    pub semilla: u64,
    /// De 0 a 1: en qué momento del crecimiento se construye. Sale de un dado.
    pub orden: f32,
}

impl Parcela {
    fn puntos(&self, encoge: f32) -> [V2; 8] {
        let (f, l) = (self.frente * (self.fondo * 0.5 - encoge), self.frente.perp() * (self.ancho * 0.5 - encoge));
        let c = self.centro;
        [c + f + l, c + f - l, c - f - l, c - f + l, c + f, c - f, c + l, c - l]
    }
    fn choca(&self, o: &Parcela) -> bool {
        let (a, b) = (self.puntos(0.2), o.puntos(0.2));
        for eje in [self.frente, self.frente.perp(), o.frente, o.frente.perp()] {
            let r = |q: &[V2; 8]| q.iter().fold((f32::MAX, f32::MIN), |(m, n), p| (m.min(p.dot(eje)), n.max(p.dot(eje))));
            let ((a0, a1), (b0, b1)) = (r(&a), r(&b));
            if a1 <= b0 || b1 <= a0 {
                return false;
            }
        }
        true
    }
}

/// Reparte parcelas de 12 × 20 m a los lados de cada calle, donde caben.
pub fn parcelas() -> Vec<Parcela> {
    let mut v: Vec<Parcela> = Vec::new();
    let mut az = Azar::new(1804);
    // La salida al bulevar (tramo 1) no lleva parcelas.
    let orden = [4usize, 5, 6, 7, 8, 10, 11, 12, 15, 16, 3, 2, 14, 9, 13, 0];
    for k in orden {
        let s = if k == 16 { CALLE_PARQUE } else { CALLES[k] };
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        for lado in [-1.0f32, 1.0] {
            let n = u.perp() * lado;
            let (ancho, fondo) = (12.0, 19.8);
            let mut t = 6.0;
            while t < largo - 6.0 {
                let p = Parcela { centro: s.a + u * t + n * (s.m + ACERA + fondo * 0.5), frente: -n, ancho, fondo, semilla: 0, orden: 0.0 };
                let libre = p.puntos(0.0).iter().all(|q| dist_calle(*q) > ACERA - 0.35 && dentro(*q, &CONTORNO) && !en_parque(*q));
                if libre && !v.iter().any(|o| o.choca(&p)) {
                    v.push(Parcela { semilla: az.u32() as u64, orden: az.f(), ..p });
                    t += ancho;
                } else {
                    t += 0.5;
                }
            }
        }
    }
    v
}

// ---------------------------------------------------------------- postes y rampas

#[derive(Clone, Copy, Debug)]
pub struct Poste {
    pub p: V2,
    /// Hacia dónde apunta el brazo de la lámpara.
    pub hacia: V2,
}

/// Postes de alumbrado, cada treinta metros, en la franja verde.
pub fn postes() -> Vec<Poste> {
    let mut v: Vec<Poste> = Vec::new();
    for (i, s) in calles().enumerate() {
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        let lados: &[f32] = if i == 0 { &[-1.0, 1.0] } else { &[1.0] };
        for (j, lado) in lados.iter().enumerate() {
            let n = u.perp() * *lado;
            let paso = largo / (largo / 31.0).round().max(1.0);
            let mut t = paso * (0.5 + 0.25 * j as f32);
            while t < largo {
                let p = s.a + u * t + n * (s.m + 0.65);
                let d = dist_calle(p);
                if d > 0.35 && d < 1.1 && v.iter().all(|o| (o.p - p).len() > 17.0) && (p - PORTICO).len() > 16.0 {
                    v.push(Poste { p, hacia: -n });
                }
                t += paso;
            }
        }
    }
    v
}

/// Faroles bajos del parque.
pub fn faroles() -> Vec<V2> {
    let mut v = vec![v2(147.0, -48.5), v2(168.0, -55.5), v2(179.0, -101.5), v2(209.5, -45.0), v2(213.8, -30.5), v2(199.0, -26.5), v2(171.0, -117.5)];
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU + 0.35;
        v.push(CIRCULO + v2(a.cos(), a.sin()) * (CIRCULO_R + 2.2));
    }
    v.push(v2(20.0, 106.5));
    v.push(v2(36.0, 104.5));
    v
}

/// Rampas de acera (las azules de las esquinas): lugar y dirección de la calle que cruzan.
pub fn rampas() -> Vec<(V2, V2)> {
    let todas: Vec<&Tramo> = calles().collect();
    let mut v: Vec<(V2, V2)> = Vec::new();
    for (i, s) in todas.iter().enumerate() {
        if i == 1 {
            continue;
        }
        let u = (s.b - s.a).norm();
        for (extremo, hacia) in [(s.a, u), (s.b, -u)] {
            if !todas.iter().enumerate().any(|(j, o)| j != i && dist_seg(extremo, o.a, o.b) < 9.0) {
                continue;
            }
            for lado in [-1.0f32, 1.0] {
                // Avanza desde el cruce hasta que la acera de este lado queda libre.
                let n = u.perp() * lado;
                for k in 8..60 {
                    let p = extremo + hacia * (k as f32 * 0.5) + n * (s.m + FRANJA * 0.55);
                    let d = dist_calle(p);
                    if d > 0.42 && d < 0.75 {
                        if v.iter().all(|(q, _)| (*q - p).len() > 4.0) {
                            v.push((p, u));
                        }
                        break;
                    }
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn parcelas_sin_encimarse_ni_invadir_calles() {
        let v = parcelas();
        assert!((190..=300).contains(&v.len()), "parcelas: {}", v.len());
        for (i, a) in v.iter().enumerate() {
            assert!(dist_calle(a.centro) > 5.0);
            assert!(!en_parque(a.centro));
            for b in &v[i + 1..] {
                assert!(!a.choca(b));
            }
        }
    }

    #[test]
    fn el_parque_queda_libre_y_los_senderos_dentro() {
        for p in [ARBOL, PLAZOLETA, CIRCULO, KIOSCO, PABELLON, JARDINERA] {
            assert!(en_parque(p), "{p:?}");
            assert!(dist_calle(p) > 8.0);
        }
        assert!(dist_sendero(PLAZOLETA) < 0.0);
        assert!(dist_sendero(CIRCULO) > 5.0);
        assert!(dist_sendero(CIRCULO + v2(CIRCULO_R, 0.0)) < 0.0);
    }

    #[test]
    fn la_loma_sube_hacia_el_arbol() {
        assert_eq!(altura(v2(0.0, 0.0)), 0.0);
        assert!(altura(PLAZOLETA) < 0.05);
        let h = altura(ARBOL);
        assert!((0.9..1.4).contains(&h), "altura en el árbol: {h}");
        // Sin escalones fuera de las gradas.
        for i in 0..4000 {
            let p = ARBOL + v2((i % 80) as f32 - 40.0, (i / 80) as f32 * 1.6 - 40.0);
            if ((p - PLAZOLETA).len() - 12.0).abs() < 3.5 {
                continue;
            }
            assert!((altura(p) - altura(p + v2(0.2, 0.1))).abs() < 0.12, "{p:?}");
        }
    }

    #[test]
    fn postes_fuera_de_la_calzada() {
        let v = postes();
        assert!((40..=110).contains(&v.len()), "postes: {}", v.len());
        assert!(v.iter().all(|p| dist_calle(p.p) > 0.3));
        assert!((20..=80).contains(&rampas().len()), "rampas: {}", rampas().len());
    }
}
