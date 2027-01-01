//! El trazado: calles, muro, parques, árboles grandes y parcelas.
//!
//! Las calles, el muro y los parques siguen la forma que se ve en los mapas públicos, con un par de metros de error.
//! Las parcelas se reparten con una regla (12 m de frente a lo largo de cada calle) y las casas salen de un dado:
//! ninguna corresponde a una vivienda real. No hay números de lote ni nombres.
//! El origen (0, 0) está en la avenida central.

use crate::mates::*;
use std::sync::LazyLock;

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

/// Calles interiores. Donde una calle llega a otra termina antes del eje, para que la acera de enfrente quede recta.
/// Las tres primeras son la avenida: mitad norte, mitad sur (con jardineras al centro) y entrada.
pub const CALLES: [Tramo; 18] = [
    t(-9.4, -165.8, 0.3, 36.0, 6.0),
    t(0.3, 36.0, 5.5, 146.0, 7.2),
    t(5.5, 146.0, 8.6, 211.0, 8.2),
    t(-123.4, -208.3, -161.2, 140.5, 3.6), // oeste
    t(-123.4, -208.3, 131.6, -122.8, 3.6), // norte
    t(-124.2, -166.0, -8.6, -92.0, 3.6),
    t(-130.2, -108.6, -5.8, -29.2, 3.6),
    t(-136.5, -49.4, -2.7, 34.7, 3.6),
    t(-142.8, 8.6, 0.3, 97.7, 3.6),
    t(-149.0, 65.6, -40.7, 134.2, 3.6),
    t(-154.4, 119.3, 1.8, 139.7, 3.6), // sur, lado oeste
    t(-2.7, -89.8, 180.1, 26.8, 3.6),
    t(0.3, -24.8, 158.3, 74.2, 3.6),
    t(3.2, 36.8, 139.8, 125.4, 3.6),
    t(8.5, 135.6, 128.5, 169.5, 3.6),  // sur, lado este
    t(180.1, 26.8, 128.5, 169.5, 3.6), // este
    t(41.9, -148.5, 46.3, -62.8, 3.6),
    t(96.7, -130.4, 101.4, -27.8, 3.6), // junto al parque
];

/// Centro de la avenida a la altura `z`.
pub fn avenida(z: f32) -> V2 {
    v2(-9.6 + 16.0 * (z + 170.3) / 334.3, z)
}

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

/// Por donde va el muro perimetral, en el sentido del reloj visto desde arriba: el interior queda a la derecha.
pub const CONTORNO: [V2; 11] = [
    v2(-148.4, -229.7),
    v2(-112.0, -218.6),
    v2(-52.0, -206.5),
    v2(258.5, -113.2),
    v2(141.4, 211.2),
    v2(28.3, 178.8),
    v2(17.7, 170.6),
    v2(-4.5, 166.0),
    v2(-14.0, 164.6),
    v2(-158.2, 149.3),
    v2(-188.6, 143.6),
];
/// Lado del contorno que no lleva muro: ahí está el pórtico.
pub const HUECO: usize = 6;

/// Centro y medias medidas del trozo de afuera que también se cuida: la entrada desde el bulevar.
pub const ANTESALA: (V2, V2) = (v2(8.0, 182.0), v2(27.0, 17.0));

// ---------------------------------------------------------------- parque principal

pub const ARBOL: V2 = v2(190.0, -11.0);
pub const PLAZOLETA: V2 = v2(206.5, -27.5);
pub const PLAZOLETA_R: f32 = 4.6;
/// Sendero redondo alrededor de los juegos.
pub const CIRCULO: V2 = v2(188.2, -71.5);
pub const CIRCULO_R: f32 = 16.0;
/// Kiosco de ocho lados.
pub const KIOSCO: V2 = v2(154.6, -45.5);
/// Kiosco grande: el pabellón de columnas blancas al final de la calle norte. Su largo va paralelo a la calle.
pub const PABELLON: V2 = v2(161.0, -118.0);
pub const PABELLON_GIRO: f32 = -0.3247;
/// Medias medidas de la losa del kiosco grande, y centro y medias medidas del baño, en el marco del kiosco.
pub const PABELLON_M: V2 = v2(7.5, 4.3);
pub const BANO: (V2, V2) = (v2(8.0, -8.2), v2(2.7, 2.25));
pub const JARDINERA: V2 = v2(240.0, -103.0);
/// Radio y altura de cada grada del anfiteatro, del más bajo al más alto.
pub const GRADAS: [(f32, f32); 3] = [(8.2, 0.42), (9.7, 0.84), (11.2, 1.26)];
/// Media abertura de las gradas, en radianes, alrededor de la dirección plazoleta → árbol.
pub const GRADAS_ABRE: f32 = 1.05;

/// Zonas verdes del parque principal, hasta el muro por el norte y el este.
pub const PARQUE: [V2; 16] = [
    v2(143.9, -147.6),
    v2(258.4, -113.3),
    v2(203.4, 39.6),
    v2(183.5, 35.6),
    v2(181.0, 20.0),
    v2(189.5, 7.0),
    v2(179.7, -0.4),
    v2(179.6, -9.8),
    v2(140.6, -34.9),
    v2(121.4, -17.7),
    v2(108.0, -26.4),
    v2(107.0, -45.2),
    v2(128.9, -53.9),
    v2(125.9, -117.2),
    v2(134.0, -119.0),
    v2(137.2, -127.6),
];

// ---------------------------------------------------------------- parques entre calles

/// Parque que va de una calle a la otra, con muritos a los lados: centro, rumbo de las calles, medio ancho y fondo hacia cada una.
pub struct Solar {
    pub c: V2,
    pub u: V2,
    pub a: f32,
    pub v0: f32,
    pub v1: f32,
}

impl Solar {
    /// Del marco del parque (x a lo largo de la calle, y hacia la calle del sur) al mundo.
    pub fn p(&self, x: f32, y: f32) -> V2 {
        self.c + self.u * x + self.u.perp() * y
    }
    /// Giro para que algo mire hacia una dirección del marco del parque.
    pub fn giro(&self, x: f32, y: f32) -> f32 {
        let d = self.u * x + self.u.perp() * y;
        d.x.atan2(d.y)
    }
    fn esquinas(&self) -> Vec<V2> {
        vec![self.p(-self.a, self.v0), self.p(self.a, self.v0), self.p(self.a, self.v1), self.p(-self.a, self.v1)]
    }
}

/// El del árbol redondo, al oeste de la avenida.
pub const SOLAR_ARBOL: Solar = Solar { c: v2(-64.5, 87.1), u: v2(0.849, 0.5284), a: 9.7, v0: -19.3, v1: 20.9 };
/// El de las dos torres de juegos, más al norte.
pub const SOLAR_TORRES: Solar = Solar { c: v2(-65.3, -97.3), u: v2(0.8425, 0.5387), a: 9.7, v0: -20.1, v1: 19.5 };
/// Esquina de la avenida con la calle sureste: árbol con anillo de concreto.
pub const ESQUINA_SUR: [V2; 4] = [v2(14.2, 131.4), v2(12.5, 94.4), v2(33.3, 102.0), v2(28.6, 134.9)];
/// Esquina de la avenida con la calle del medio.
pub const ESQUINA_MEDIO: [V2; 4] = [v2(9.6, 33.4), v2(8.8, 9.6), v2(26.6, 21.8), v2(18.4, 39.2)];
/// Franja junto al muro oeste, con el árbol, la glorieta y el tobogán.
pub const FRANJA_OESTE: [V2; 4] = [v2(-145.8, -57.8), v2(-152.9, 8.4), v2(-173.7, 8.4), v2(-166.6, -57.8)];
/// Franja junto al muro norte.
pub const FRANJA_NORTE: [V2; 5] = [v2(-148.3, -229.5), v2(-112.0, -218.4), v2(-54.4, -206.8), v2(-58.6, -193.2), v2(-149.0, -223.4)];

/// Contornos de todos los parques. Ahí no se reparten parcelas.
pub fn parques() -> &'static [Vec<V2>] {
    static P: LazyLock<Vec<Vec<V2>>> = LazyLock::new(|| {
        vec![PARQUE.to_vec(), SOLAR_ARBOL.esquinas(), SOLAR_TORRES.esquinas(), ESQUINA_SUR.to_vec(), ESQUINA_MEDIO.to_vec(), FRANJA_OESTE.to_vec(), FRANJA_NORTE.to_vec()]
    });
    &P
}

/// Anillo de concreto alrededor del árbol de la esquina sur: centro y radio.
pub const ANILLO: (V2, f32) = (v2(24.0, 104.0), 3.9);

/// Medio ancho de los senderos de concreto.
pub const SENDERO_M: f32 = 0.9;

/// Senderos de todos los parques, en tramos cortos que siguen curvas suaves.
pub fn senderos() -> &'static [(V2, V2)] {
    static S: LazyLock<Vec<(V2, V2)>> = LazyLock::new(|| {
        let (d, g) = (&SOLAR_ARBOL, &SOLAR_TORRES);
        let caminos: Vec<Vec<V2>> = vec![
            // De la calle al sendero redondo, pasando junto al kiosco.
            vec![v2(109.2, -27.6), v2(122.0, -35.4), v2(137.0, -44.6), v2(152.0, -53.4), v2(164.5, -57.2), v2(174.0, -64.0)],
            // Del sendero redondo al kiosco grande.
            vec![v2(175.6, -81.4), v2(170.0, -89.0), v2(163.0, -96.5), v2(159.8, -105.0), v2(159.7, -113.9)],
            // Del sendero redondo a la plazoleta, haciendo una S.
            vec![v2(188.9, -55.6), v2(190.6, -48.8), v2(194.0, -42.6), v2(192.2, -36.4), v2(196.6, -31.8), v2(202.6, -30.2)],
            [(6.5, 21.2), (6.3, 15.0), (4.0, 8.4), (2.9, 2.2), (0.6, -4.4), (-4.0, -9.6), (-6.3, -14.6), (-6.5, -19.6)].map(|(x, y)| d.p(x, y)).to_vec(),
            [(6.5, 19.8), (6.1, 13.6), (3.4, 7.6), (3.5, 1.0), (3.1, -6.0), (-2.4, -11.2), (-6.0, -15.6), (-6.5, -20.4)].map(|(x, y)| g.p(x, y)).to_vec(),
            // Esquina sur: de la rampa al anillo del árbol, y del anillo a la avenida.
            vec![v2(15.6, 130.0), v2(15.2, 122.0), v2(16.7, 114.4), v2(20.9, 107.4)],
            vec![v2(20.6, 101.6), v2(16.8, 99.2), v2(12.8, 98.4)],
            vec![v2(10.8, 32.0), v2(13.7, 26.8), v2(14.6, 21.2), v2(12.6, 15.8), v2(8.9, 12.6)],
            vec![v2(-148.8, -33.0), v2(-155.4, -31.0), v2(-161.6, -25.6), v2(-163.2, -17.4), v2(-161.4, -8.8), v2(-157.0, -2.4), v2(-152.2, 1.6)],
            vec![v2(-102.0, -207.4), v2(-100.0, -210.9), v2(-94.6, -211.8), v2(-88.6, -209.0), v2(-86.4, -202.4)],
        ];
        let mut v = Vec::new();
        for c in caminos {
            let c: Vec<V3> = c.iter().map(|p| p.y(0.0)).collect();
            let n = (c.len() - 1) * 2;
            let p: Vec<V2> = (0..=n).map(|i| curva(&c, i as f32 * 0.5).xz()).collect();
            v.extend(p.windows(2).map(|w| (w[0], w[1])));
        }
        v
    });
    &S
}

/// Árboles grandes que ya se ven en la imagen satelital: lugar y radio de la copa.
pub const ARBOLES: [(V2, f32); 9] = [
    (v2(-67.3, 86.2), 11.0),
    (v2(24.0, 104.0), 11.5),
    (v2(25.0, 153.6), 11.0),
    (v2(-33.5, 168.2), 12.5),
    (v2(133.6, 127.6), 9.5),
    (v2(-164.6, -2.6), 11.5),
    (v2(-126.0, 181.5), 12.0),
    (v2(212.0, 118.0), 14.0),
    (v2(43.6, 158.8), 12.0),
];
/// El de la esquina este crece en una isla redonda que se mete en la calle.
pub const ISLA_ARBOL: (V2, f32) = (ARBOLES[4].0, 2.5);

/// Pórtico de entrada: centro, giro y medias medidas.
pub const PORTICO: V2 = v2(6.6, 167.8);
pub const PORTICO_GIRO: f32 = 0.02;
pub const PORTICO_M: V2 = v2(11.2, 5.0);
/// Carriles del pórtico, medidos desde su centro: a qué distancia pasa un vehículo.
pub const CARRIL: f32 = 6.4;

/// Jardineras del centro de la avenida: dos extremos y medio ancho. La primera queda recién pasado el pórtico; la última, afuera.
pub const JARDINERAS_AVENIDA: [(V2, V2, f32); 4] =
    [(v2(6.0, 155.0), v2(5.6, 147.6), 2.0), (v2(4.5, 127.2), v2(3.2, 99.6), 1.1), (v2(2.5, 84.0), v2(1.2, 56.4), 1.1), (v2(7.7, 188.0), v2(8.0, 195.0), 1.7)];

// ---------------------------------------------------------------- distancias

pub fn calles() -> impl Iterator<Item = &'static Tramo> {
    CALLES.iter()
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
    let mut d = senderos().iter().fold(1e6f32, |d, (a, b)| smin(d, dist_seg(p, *a, *b) - SENDERO_M, 1.6));
    d = smin(d, ((p - CIRCULO).len() - CIRCULO_R).abs() - 1.05, 1.6);
    d = smin(d, ((p - ANILLO.0).len() - ANILLO.1).abs() - 0.9, 1.6);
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
    parques().iter().any(|q| dentro(p, q))
}

/// Del mundo al marco del kiosco grande: x a lo largo, y hacia el sur.
pub fn en_pabellon(p: V2) -> V2 {
    (p - PABELLON).y(0.0).gira_y(-PABELLON_GIRO).xz()
}

/// Del marco del pórtico al mundo: x hacia el este, y hacia afuera.
pub fn del_portico(p: V2) -> V2 {
    PORTICO + p.y(0.0).gira_y(PORTICO_GIRO).xz()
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

/// Fondo normal de una parcela. Las casas están pensadas para este.
pub const FONDO: f32 = 19.8;

impl Parcela {
    /// Cuánto se acorta la casa cuando la parcela tiene menos fondo.
    pub fn corto(&self) -> f32 {
        ((self.fondo - 1.2) / (FONDO - 1.2)).min(1.0)
    }
    /// Centro del marco de la casa: medio fondo (ya acortado) detrás de la acera.
    pub fn marco(&self) -> V2 {
        self.centro + self.frente * (self.fondo * 0.5 - FONDO * 0.5 * self.corto())
    }
    fn puntos(&self, encoge: f32) -> [V2; 8] {
        let (f, l) = (self.frente * (self.fondo * 0.5 - encoge), self.frente.perp() * (self.ancho * 0.5 - encoge));
        let c = self.centro;
        [c + f + l, c + f - l, c - f - l, c - f + l, c + f, c - f, c + l, c - l]
    }
    fn choca(&self, o: &Parcela) -> bool {
        if (self.centro - o.centro).len() > 34.0 {
            return false;
        }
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

/// Reparte parcelas de 12 m de frente a los lados de cada calle, donde caben. Las que dan al muro llegan hasta él:
/// si ahí queda menos fondo, la parcela se acorta.
pub fn parcelas() -> Vec<Parcela> {
    let mut v: Vec<Parcela> = Vec::new();
    let mut az = Azar::new(1804);
    // La entrada (tramo 2) no lleva parcelas.
    for k in [5usize, 6, 7, 8, 9, 11, 12, 13, 16, 17, 4, 3, 15, 10, 14, 1, 0] {
        let s = CALLES[k];
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        for lado in [-1.0f32, 1.0] {
            let n = u.perp() * lado;
            let ancho = 12.0;
            let mut t = 6.0;
            while t < largo - 6.0 {
                let cabe = (0..6).find_map(|i| {
                    let fondo = FONDO - i as f32 * 1.2;
                    let p = Parcela { centro: s.a + u * t + n * (s.m + ACERA + fondo * 0.5), frente: -n, ancho, fondo, semilla: 0, orden: 0.0 };
                    let libre = p.puntos(0.0).iter().all(|q| dist_calle(*q) > ACERA - 0.35 && !en_parque(*q)) && p.puntos(-0.3).iter().all(|q| dentro(*q, &CONTORNO));
                    (libre && !v.iter().any(|o| o.choca(&p))).then_some(p)
                });
                if let Some(p) = cabe {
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
    /// Postes de la misma línea, uno tras otro: entre ellos cuelgan los cables.
    pub linea: usize,
}

/// Postes de alumbrado, cada treinta metros, en la franja verde.
pub fn postes() -> Vec<Poste> {
    let mut v: Vec<Poste> = Vec::new();
    for (i, s) in calles().enumerate() {
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        // La avenida los lleva de los dos lados; las calles de la orilla, del lado del muro.
        let lados: &[f32] = match i {
            0 | 1 => &[-1.0, 1.0],
            4 | 15 => &[-1.0],
            _ => &[1.0],
        };
        for (j, lado) in lados.iter().enumerate() {
            let n = u.perp() * *lado;
            let paso = largo / (largo / 31.0).round().max(1.0);
            let mut t = paso * (0.5 + 0.25 * j as f32);
            while t < largo {
                let p = s.a + u * t + n * (s.m + 0.65);
                let d = dist_calle(p);
                if d > 0.35 && d < 1.1 && v.iter().all(|o| (o.p - p).len() > 17.0) && (p - PORTICO).len() > 16.0 && (p - ISLA_ARBOL.0).len() > 5.0 {
                    v.push(Poste { p, hacia: -n, linea: if i < 2 { j } else { i } });
                }
                t += paso;
            }
        }
    }
    v
}

/// Reflectores altos de las áreas comunes.
pub fn faroles() -> Vec<V2> {
    vec![v2(209.6, -37.6), v2(194.6, -53.2), v2(171.4, -94.0), v2(150.4, -91.0), v2(227.4, -56.0), v2(241.0, -89.0), v2(138.4, -51.6), v2(-124.6, -217.4)]
}

/// Señales de alto: una en cada esquina donde una calle llega a otra, a la derecha de quien llega.
pub fn altos() -> Vec<(V2, V2)> {
    let mut v: Vec<(V2, V2)> = Vec::new();
    for (i, s) in calles().enumerate().skip(3) {
        let u = (s.b - s.a).norm();
        for (extremo, hacia) in [(s.a, u), (s.b, -u)] {
            // Solo donde la otra calle sigue de largo.
            let cruza = calles().enumerate().any(|(j, o)| j != i && dist_seg(extremo, o.a, o.b) < 5.5 && (o.a - extremo).len() > 12.0 && (o.b - extremo).len() > 12.0);
            if !cruza {
                continue;
            }
            let der = (-hacia).perp();
            for k in 8..60 {
                let p = extremo + hacia * (k as f32 * 0.5) + der * (s.m + 0.62);
                let d = dist_calle(p);
                if d > 0.5 && d < 0.8 {
                    if v.iter().all(|(q, _)| (*q - p).len() > 6.0) {
                        v.push((p, hacia));
                    }
                    break;
                }
            }
        }
    }
    v
}

/// Rampas de acera (las azules de las esquinas): lugar y hacia dónde queda la calzada.
pub fn rampas() -> Vec<(V2, V2)> {
    let todas: Vec<&Tramo> = calles().collect();
    let mut v: Vec<(V2, V2)> = Vec::new();
    for (i, s) in todas.iter().enumerate() {
        if i == 2 {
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
                            v.push((p, -n));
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
        assert!((230..=300).contains(&v.len()), "parcelas: {}", v.len());
        for (i, a) in v.iter().enumerate() {
            assert!(dist_calle(a.centro) > 5.0);
            for q in a.puntos(0.1) {
                assert!(!en_parque(q) && dentro(q, &CONTORNO), "{q:?} fuera de lugar");
            }
            for b in &v[i + 1..] {
                assert!(!a.choca(b));
            }
        }
    }

    /// La orilla de afuera lleva parcelas entre el muro y la calle por los cuatro lados.
    #[test]
    fn la_orilla_lleva_parcelas_contra_el_muro() {
        let v = parcelas();
        let fila = |k: usize, lado: f32| {
            let s = CALLES[k];
            let n = (s.b - s.a).norm().perp() * lado;
            v.iter().filter(|p| p.frente.dot(n) < -0.99 && dist_seg(p.centro, s.a, s.b) < 18.0).count()
        };
        let (norte, oeste, este, sureste, suroeste) = (fila(4, -1.0), fila(3, 1.0), fila(15, -1.0), fila(14, 1.0), fila(10, 1.0));
        println!("orilla: norte {norte}, oeste {oeste}, este {este}, sureste {sureste}, suroeste {suroeste}");
        assert!(norte >= 14, "norte {norte}");
        assert!(oeste >= 18, "oeste {oeste}");
        assert!(este >= 7 && sureste >= 6 && suroeste >= 9, "{este} {sureste} {suroeste}");
        // Ninguna toca el muro, y todas dejan lugar para la casa.
        assert!(v.iter().all(|p| dist_poli(p.centro, &CONTORNO) < -6.5 && p.corto() > 0.64));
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
        // Los senderos van de la acera hacia adentro: no pisan la calle ni salen de los parques.
        assert!(senderos().len() <= 120, "{}", senderos().len());
        for (a, b) in senderos() {
            let m = a.lerp(*b, 0.5);
            assert!(dist_calle(m) > 0.9, "{m:?} a {}", dist_calle(m));
            assert!(dentro(m, &CONTORNO));
        }
        // El baño queda al norte del kiosco grande, sin tocarlo.
        let b = PABELLON + v2(BANO.0.x, BANO.0.y).y(0.0).gira_y(PABELLON_GIRO).xz();
        assert!(b.y < PABELLON.y - 3.0 && b.x > PABELLON.x, "{b:?}");
        assert!(BANO.0.y + BANO.1.y < -PABELLON_M.y - 1.0);
        assert!((en_pabellon(b) - BANO.0).len() < 1e-3);
    }

    #[test]
    fn todo_queda_dentro_del_muro() {
        for q in parques() {
            for p in q {
                assert!(dist_poli(*p, &CONTORNO) < 0.6, "{p:?} se sale del muro");
            }
        }
        for s in CALLES.iter().enumerate().filter(|(i, _)| *i != 2).map(|x| x.1) {
            for i in 0..=40 {
                let p = s.a.lerp(s.b, i as f32 / 40.0);
                assert!(dist_poli(p, &CONTORNO) < -s.m - 1.5, "la calle se acerca demasiado al muro en {p:?}");
            }
        }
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
    fn postes_y_senales_fuera_de_la_calzada() {
        let v = postes();
        println!("postes {} rampas {} altos {}", v.len(), rampas().len(), altos().len());
        assert!((40..=110).contains(&v.len()), "postes: {}", v.len());
        assert!(v.iter().all(|p| dist_calle(p.p) > 0.3));
        assert!((20..=90).contains(&rampas().len()), "rampas: {}", rampas().len());
        assert!((12..=40).contains(&altos().len()));
        assert!(altos().iter().all(|(p, _)| dist_calle(*p) > 0.3));
        // Cada rampa mira a la calzada.
        for (p, d) in rampas() {
            assert!(dist_calle(p + d) < 0.0 && dist_calle(p - d) > 1.0, "rampa al revés en {p:?}");
        }
    }
}
