//! El trazado: calles, muro, parques, árboles grandes y parcelas.
//!
//! Las calles, el muro y los parques siguen la forma que se ve en los mapas públicos, con un par de metros de error.
//! Las parcelas se reparten con una regla (12 m de frente a lo largo de cada calle) y las casas salen de un dado:
//! ninguna corresponde a una vivienda real. No hay números de lote ni nombres.
//! El origen (0, 0) está en la avenida central.

use crate::mates::*;
use std::sync::LazyLock;

/// Desde el borde de la calle: hasta dónde llegan el bordillo, la franja verde y la acera.
pub const BORDILLO: f32 = 0.26;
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
    /// Orden de paso en los cruces: la de número menor sigue de largo y la otra empieza en su orilla.
    pub rango: f32,
    /// Termina en `b` con un corte recto, sin esquina redonda ni acera alrededor.
    pub corte: bool,
}

impl Tramo {
    pub fn largo(&self) -> f32 {
        (self.b - self.a).len()
    }
    pub fn u(&self) -> V2 {
        (self.b - self.a).norm()
    }
    /// Distancia al borde de la calzada: negativa adentro.
    pub fn dist(&self, p: V2) -> f32 {
        let pasa = (p - self.b).dot(self.u());
        if self.corte && pasa > 0.0 { pasa.max((p - self.b).cruz(self.u()).abs() - self.m) } else { dist_seg(p, self.a, self.b) - self.m }
    }
}

const fn t(ax: f32, az: f32, bx: f32, bz: f32, m: f32, rango: f32) -> Tramo {
    Tramo { a: v2(ax, az), b: v2(bx, bz), m, rango, corte: false }
}

/// Calles interiores. Donde una calle llega a otra termina antes del eje, para que la acera de enfrente quede recta.
/// Las tres primeras son la avenida: mitad norte, mitad sur (con jardineras al centro) y entrada.
pub const CALLES: [Tramo; 18] = [
    t(-9.4, -165.8, 0.3, 36.0, 6.0, 0.0),
    t(0.3, 36.0, 5.5, 146.0, 7.2, 0.0),
    t(5.5, 146.0, 8.6, 211.0, 8.2, 0.0),
    Tramo { corte: true, ..t(-123.4, -208.3, -162.2, 149.77, 3.6, 1.0) }, // oeste: llega hasta la salida secundaria
    Tramo { corte: true, ..t(-123.4, -208.3, 131.6, -122.8, 3.6, 1.0) },  // norte: se corta frente al kiosco grande
    t(-124.2, -166.0, -8.6, -92.0, 3.6, 2.0),
    t(-130.2, -108.6, -5.8, -29.2, 3.6, 2.0),
    t(-136.5, -49.4, -2.7, 34.7, 3.6, 2.0),
    t(-142.8, 8.6, 0.3, 97.7, 3.6, 2.0),
    t(-149.0, 65.6, -40.7, 134.2, 3.6, 2.0),
    t(-154.4, 119.3, 1.8, 139.7, 3.6, 1.5), // sur, lado oeste
    t(-2.7, -89.8, 180.1, 26.8, 3.6, 1.0),
    t(0.3, -24.8, 158.3, 74.2, 3.6, 2.0),
    t(3.2, 36.8, 139.8, 125.4, 3.6, 2.0),
    t(8.5, 135.6, 128.5, 169.5, 3.6, 1.0),  // sur, lado este
    t(180.1, 26.8, 128.5, 169.5, 3.6, 1.0), // este
    t(41.9, -148.5, 46.3, -62.8, 3.6, 2.0),
    t(96.7, -130.4, 101.4, -27.8, 3.6, 2.0), // junto al parque
];

/// Redondel del árbol grande del este, en medio de la boca de la calle: centro y radio de la jardinera.
pub const REDONDEL: (V2, f32) = (v2(136.4, 125.9), 3.3);
/// Ahí la calle se ensancha para que los vehículos le den la vuelta: una franja de un punto al otro, con su medio ancho.
pub const BOCA: (V2, V2, f32) = (REDONDEL.0, v2(134.2, 132.0), 6.8);

/// Salida secundaria: en qué lado del contorno está, su centro y medio ancho. El portón va de bordillo a bordillo.
pub const SALIDA: (usize, V2, f32) = (9, v2(-162.07, 148.57), 3.72);
/// Camino de tierra de la salida al bulevar.
pub const TERRACERIA: [(V2, V2, f32); 3] =
    [(v2(-162.3, 150.5), v2(-165.6, 162.0), 4.4), (v2(-165.6, 162.0), v2(-175.0, 173.5), 3.6), (v2(-175.0, 173.5), v2(-186.0, 184.0), 3.8)];

/// Donde el concreto de una calle se junta con el de otra: una recta, con su normal hacia la calle que llega.
#[derive(Clone, Copy, Debug)]
pub struct Encuentro {
    pub p: V2,
    pub n: V2,
    /// Las dos calles son una sola que dobla: la recta parte la esquina en dos.
    pub curva: bool,
}

/// Suelo de grava, en manchas redondas: centro, radio y cuánto tarda en perderse. La primera es la del árbol grande;
/// las otras, donde se parquea al final de la calle norte.
pub const GRAVA: [(V2, f32, f32); 6] = [
    (ARBOL, 16.0, 9.0),
    (v2(134.9, -123.2), 3.9, 1.5),
    (v2(134.4, -119.8), 4.1, 1.6),
    (v2(137.1, -120.3), 3.6, 1.6),
    (v2(136.6, -117.1), 3.2, 1.6),
    (v2(138.2, -114.1), 2.9, 1.7),
];

/// Con qué se encuentra la punta 0 (`a`) o 1 (`b`) de una calle: la orilla de la que sigue de largo, o la línea que
/// parte una curva.
pub fn encuentro(i: usize, punta: usize) -> Option<Encuentro> {
    let s = &CALLES[i];
    let (e, otro) = if punta == 0 { (s.a, s.b) } else { (s.b, s.a) };
    let j = (0..CALLES.len())
        .filter(|j| *j != i && CALLES[*j].rango <= s.rango && dist_seg(e, CALLES[*j].a, CALLES[*j].b) - CALLES[*j].m < 2.6)
        // Primero la más importante; entre dos mitades de la avenida, la que queda de frente.
        .min_by(|a, b| {
            let de_lado = |o: &Tramo| (-(e - o.a).dot(o.u())).max((e - o.b).dot(o.u())).max(0.0);
            let (a, b) = (&CALLES[*a], &CALLES[*b]);
            a.rango.total_cmp(&b.rango).then(de_lado(a).total_cmp(&de_lado(b))).then(a.dist(e).total_cmp(&b.dist(e)))
        })?;
    let o = &CALLES[j];
    if o.rango < s.rango {
        let n = o.u().perp();
        let n = if (otro - o.a).dot(n) < 0.0 { -n } else { n };
        return Some(Encuentro { p: o.a + n * o.m, n, curva: false });
    }
    // Misma importancia: una curva, si de verdad dobla.
    let (c, f) = if (o.a - e).len() < (o.b - e).len() { (o.a, o.b) } else { (o.b, o.a) };
    let d = (otro - e).norm() + (f - c).norm();
    if (c - e).len() > 1.0 || d.len() < 0.35 {
        return None;
    }
    let n = d.norm().perp();
    Some(Encuentro { p: e, n: if (otro - e).dot(n) < 0.0 { -n } else { n }, curva: true })
}

/// Centro de la avenida a la altura `z`.
pub fn avenida(z: f32) -> V2 {
    v2(-9.6 + 16.0 * (z + 170.3) / 334.3, z)
}

/// Bulevar y carretera que pasan por fuera.
pub const VIAS: [Tramo; 11] = [
    t(-424.0, 97.0, -289.0, 166.0, 11.0, 0.0),
    t(-289.0, 166.0, -186.0, 194.0, 11.0, 0.0),
    t(-186.0, 194.0, -84.0, 203.5, 11.0, 0.0),
    t(-84.0, 203.5, 8.0, 210.0, 11.0, 0.0),
    t(8.0, 210.0, 84.0, 232.0, 11.0, 0.0),
    t(84.0, 232.0, 172.0, 266.0, 11.0, 0.0),
    t(172.0, 266.0, 262.0, 302.0, 11.0, 0.0),
    t(296.0, -330.0, 313.0, -220.0, 5.2, 0.0),
    t(313.0, -220.0, 338.0, 20.0, 5.2, 0.0),
    t(338.0, 20.0, 331.0, 128.0, 5.2, 0.0),
    t(331.0, 128.0, 226.0, 372.0, 5.2, 0.0),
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
pub const PLAZA: V2 = v2(206.5, -27.5);
pub const PLAZA_R: f32 = 4.6;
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
/// Una grada de la plaza: radio de su frente al centro, cuánto se abre hacia las puntas, media abertura en radianes y
/// altura del asiento.
pub struct Grada {
    pub r: f32,
    pub abre: f32,
    pub ang: f32,
    pub h: f32,
}
/// De la más baja a la más alta. Al centro cada una empieza donde termina la de abajo; hacia las puntas se separan, y
/// entre una y otra queda césped a la altura del asiento: la zona es una colina y ahí también se sientan.
pub const GRADAS: [Grada; 3] =
    [Grada { r: 8.2, abre: 0.0, ang: 0.74, h: 0.40 }, Grada { r: 9.15, abre: 1.7, ang: 0.95, h: 0.78 }, Grada { r: 10.1, abre: 4.0, ang: 1.10, h: 1.16 }];
/// Fondo de cada grada.
pub const HUELLA: f32 = 0.95;
/// Cuánto baja el suelo detrás de la última.
const ESPALDA: f32 = 0.30;

impl Grada {
    /// Radio del frente a cierto ángulo del eje.
    pub fn frente(&self, ang: f32) -> f32 {
        self.r + self.abre * (ang / 1.3).powi(2)
    }
}

/// Un punto visto desde la plaza: distancia al centro y ángulo, con signo, respecto al árbol grande.
pub fn en_gradas(p: V2) -> (f32, f32) {
    let (q, e) = (p - PLAZA, eje_gradas());
    (q.len(), e.cruz(q).atan2(q.dot(e)))
}

/// Del ángulo y el radio al mundo.
pub fn de_gradas(r: f32, ang: f32) -> V2 {
    PLAZA + eje_gradas().gira(ang) * r
}

/// Altura del asiento si el punto cae en las gradas, en el concreto o en el césped que queda entre una y otra.
pub fn asiento(p: V2) -> Option<f32> {
    let (r, a) = en_gradas(p);
    let a = a.abs();
    let i = (0..3).rev().find(|i| a < GRADAS[*i].ang && r >= GRADAS[*i].frente(a))?;
    let g = &GRADAS[i];
    if r < g.frente(a) + HUELLA {
        return Some(g.h);
    }
    let arriba = GRADAS.get(i + 1)?;
    // Hacia la punta, el césped se junta con la colina.
    (r < arriba.frente(a)).then(|| mezcla(g.h - 0.04, altura(p), suave(g.ang - 0.16, g.ang, a)))
}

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

// ---------------------------------------------------------------- senderos

/// Medio ancho de los senderos: los del parque principal y los de los parques chicos.
const ANCHO: f32 = 0.9;
const CHICO: f32 = 0.8;
/// Largo de cada losa de los senderos, de junta a junta.
pub const LOSA: f32 = 1.8;
/// Cuánto se mete un sendero debajo de la acera de donde sale.
const DEBAJO: f32 = 0.5;

/// Un pedazo del eje de un sendero: una recta o un arco de círculo.
#[derive(Clone, Copy, Debug)]
pub struct Pieza {
    pub a: V2,
    pub b: V2,
    /// Centro y radio del arco. El signo del radio dice hacia qué lado dobla; con radio 0 es una recta.
    pub c: V2,
    pub r: f32,
    /// Metros recorridos al llegar a `a`.
    pub s: f32,
}

impl Pieza {
    pub fn largo(&self) -> f32 {
        if self.r == 0.0 { (self.b - self.a).len() } else { self.abre() * self.r.abs() }
    }
    /// Cuánto dobla, en radianes.
    fn abre(&self) -> f32 {
        let (a, b) = (self.a - self.c, self.b - self.c);
        a.cruz(b).abs().atan2(a.dot(b))
    }
    /// Distancia de un punto al eje (la misma cuenta que `pieza` en `plano.glsl`).
    pub fn dist(&self, p: V2) -> f32 {
        if self.r == 0.0 {
            return dist_seg(p, self.a, self.b);
        }
        let (q, g) = (p - self.c, self.r.signum());
        if (self.a - self.c).cruz(q) * g >= 0.0 && q.cruz(self.b - self.c) * g >= 0.0 {
            (q.len() - self.r.abs()).abs()
        } else {
            (p - self.a).len().min((p - self.b).len())
        }
    }
    /// Lugar y rumbo a `d` metros de donde empieza.
    pub fn en(&self, d: f32) -> (V2, V2) {
        if self.r == 0.0 {
            let u = (self.b - self.a).norm();
            return (self.a + u * d, u);
        }
        let e = (self.a - self.c).gira(d / self.r);
        (self.c + e, e.norm().perp() * self.r.signum())
    }
}

/// Un sendero de concreto. En cada vuelta dobla con un arco de círculo: así los dos bordes van siempre a la misma distancia
/// del eje y el sendero mide lo mismo de una punta a la otra.
pub struct Sendero {
    pub m: f32,
    pub piezas: Vec<Pieza>,
    /// Círculo que lo encierra, con margen: desde más lejos no hace falta medirlo.
    pub centro: V2,
    pub radio: f32,
    /// De dónde a dónde se ve, en metros recorridos. Las puntas quedan debajo de una acera, de otro sendero o de un piso.
    pub visto: (f32, f32),
}

impl Sendero {
    /// Redondea las vueltas de una línea quebrada.
    fn por(m: f32, p: &[V2]) -> Sendero {
        let n = p.len() - 1;
        let largo = |i: usize| (p[i + 1] - p[i]).len();
        // Cada tramo se reparte entre sus dos vueltas; el primero y el último solo tienen una.
        let parte = |i: usize| if i == 0 || i == n - 1 { 0.78 } else { 0.5 };
        let mut v: Vec<Pieza> = Vec::new();
        let mut pon = |a: V2, b: V2, c: V2, r: f32| {
            let s = v.last().map_or(0.0, |z: &Pieza| z.s + z.largo());
            let z = Pieza { a, b, c, r, s };
            if z.largo() > 1e-3 {
                v.push(z);
            }
        };
        let mut a = p[0];
        for i in 1..n {
            let (u, w) = ((p[i] - p[i - 1]).norm(), (p[i + 1] - p[i]).norm());
            let giro = u.cruz(w).atan2(u.dot(w));
            if giro.abs() < 0.01 {
                continue;
            }
            let t = (largo(i - 1) * parte(i - 1)).min(largo(i) * parte(i));
            let r = t / (giro * 0.5).tan();
            let (q, b) = (p[i] - u * t, p[i] + w * t);
            pon(a, q, q, 0.0);
            pon(q, b, q + u.perp() * r, r);
            a = b;
        }
        pon(a, p[n], a, 0.0);
        let centro = p.iter().fold(V2::default(), |c, q| c + *q) / p.len() as f32;
        let radio = p.iter().map(|q| (*q - centro).len()).fold(0.0, f32::max) + m + 3.0;
        let mut o = Sendero { m, piezas: v, centro, radio, visto: (0.0, 0.0) };
        let tapado = |d: f32| {
            let p = o.en(d).0;
            let k = en_pabellon(p);
            Orilla::cerca(p).dist(p) < ACERA || dist_redondos(p).0 < 0.0 || (k.x.abs() < PABELLON_M.x && k.y.abs() < PABELLON_M.y)
        };
        let busca = |de: f32, paso: f32| (0..200).map(|i| de + paso * i as f32).find(|d| !tapado(*d)).unwrap_or(de);
        o.visto = (busca(0.0, 0.02), busca(o.largo(), -0.02));
        o
    }
    pub fn largo(&self) -> f32 {
        self.piezas.last().map_or(0.0, |z| z.s + z.largo())
    }
    /// Lugar y rumbo del eje a `d` metros de donde empieza.
    pub fn en(&self, d: f32) -> (V2, V2) {
        let z = &self.piezas[self.piezas.partition_point(|z| z.s <= d).max(1) - 1];
        z.en(d - z.s)
    }
    /// Distancia al borde: negativa sobre el concreto.
    pub fn dist(&self, p: V2) -> f32 {
        if (p - self.centro).len() > self.radio {
            return 60.0;
        }
        self.piezas.iter().fold(60.0f32, |d, z| d.min(z.dist(p))) - self.m
    }
    /// Cuántas losas caben en lo que se ve, todas iguales.
    pub fn losas(&self) -> f32 {
        ((self.visto.1 - self.visto.0) / LOSA).round().max(1.0)
    }
}

/// Un sendero que sale de la acera: un punto debajo de ella, cerca de `p`, y otro `adentro` metros más allá, derecho.
fn de_la_acera(p: V2, adentro: f32) -> [V2; 2] {
    let o = Orilla::cerca(p);
    let n = o.crece(p).norm();
    let q = p + n * (ACERA - DEBAJO - o.dist(p));
    [q, q + n * adentro]
}

/// Lo mismo, pero de frente a la rampa de acera más cercana.
fn de_la_rampa(p: V2, adentro: f32) -> [V2; 2] {
    let todas = rampas();
    let (c, n) = todas.iter().map(|r| r[r.len() / 2]).min_by(|a, b| (a.0 - p).len().total_cmp(&(b.0 - p).len())).unwrap();
    [c + n * (ACERA - DEBAJO), c + n * (ACERA - DEBAJO + adentro)]
}

/// Senderos de todos los parques.
pub fn senderos() -> &'static [Sendero] {
    static S: LazyLock<Vec<Sendero>> = LazyLock::new(|| {
        // Hasta la mitad de un anillo, entrando de frente desde `p`.
        let anillo = |(c, r): (V2, f32), p: V2| c + (p - c).norm() * r;
        let une = |a: &[V2], b: &[V2], c: &[V2]| [a, b, c].concat();
        let al_reves = |[a, b]: [V2; 2]| [b, a];
        // De una calle a la otra, con las dos salidas derechas.
        let solar = |s: &Solar, medio: &[(f32, f32)]| {
            let m: Vec<V2> = medio.iter().map(|(x, y)| s.p(*x, *y)).collect();
            une(&de_la_acera(s.p(6.5, s.v1), 5.0), &m, &al_reves(de_la_acera(s.p(-6.5, s.v0), 4.6)))
        };
        let juegos = (CIRCULO, CIRCULO_R);
        // Entra al kiosco grande por la mitad del lado sur, de frente.
        let losa = |d: f32| PABELLON + v2(0.0, PABELLON_M.y + d).y(0.0).gira_y(PABELLON_GIRO).xz();
        let (k1, k2, k3, k4) = (v2(164.5, -57.2), v2(170.4, -88.4), v2(190.9, -48.6), v2(22.2, 113.5));
        vec![
            // De la esquina al sendero redondo, pasando junto al kiosco.
            Sendero::por(ANCHO, &une(&de_la_rampa(v2(106.0, -28.0), 7.0), &[v2(137.0, -44.6), v2(152.0, -53.2), k1], &[anillo(juegos, k1)])),
            // Del sendero redondo al kiosco grande.
            Sendero::por(ANCHO, &[anillo(juegos, k2), k2, v2(161.6, -97.8), losa(5.6), losa(-0.9)]),
            // Del sendero redondo a la plaza, haciendo una S.
            Sendero::por(ANCHO, &[anillo(juegos, k3), k3, v2(194.6, -42.4), v2(191.8, -35.6), v2(197.0, -31.4), PLAZA - v2(0.92, 0.39) * (PLAZA_R - 1.0)]),
            Sendero::por(CHICO, &solar(&SOLAR_ARBOL, &[(3.4, 6.0), (1.4, -3.6), (-4.6, -9.6)])),
            Sendero::por(CHICO, &solar(&SOLAR_TORRES, &[(3.6, 7.2), (3.4, -4.6), (-4.0, -11.4)])),
            // Esquina sur: de la rampa al anillo del árbol, y del anillo a la avenida.
            Sendero::por(CHICO, &une(&de_la_rampa(v2(15.0, 133.0), 10.2), &[k4], &[anillo(ANILLO, k4)])),
            Sendero::por(CHICO, &une(&[anillo(ANILLO, v2(16.9, 98.9))], &[], &al_reves(de_la_acera(v2(12.8, 98.6), 4.8)))),
            // Esquina del medio: de la rampa a la avenida.
            Sendero::por(CHICO, &une(&de_la_rampa(v2(8.8, 32.5), 4.4), &[v2(14.6, 21.0)], &al_reves(de_la_acera(v2(7.4, 13.4), 5.4)))),
            // Franja oeste.
            Sendero::por(
                CHICO,
                &une(&de_la_acera(v2(-148.4, -33.4), 6.0), &[v2(-161.2, -27.0), v2(-163.2, -17.4), v2(-161.8, -8.0)], &al_reves(de_la_acera(v2(-152.2, 0.0), 5.2))),
            ),
            // Franja norte: sube a las bancas y regresa.
            Sendero::por(CHICO, &une(&de_la_acera(v2(-103.3, -207.8), 2.0), &[v2(-97.7, -211.2), v2(-90.2, -208.7)], &al_reves(de_la_acera(v2(-87.8, -202.6), 2.0)))),
        ]
    });
    &S
}

/// Árboles grandes que ya se ven en la imagen satelital: lugar y radio de la copa.
pub const ARBOLES: [(V2, f32); 9] = [
    (v2(-67.3, 86.2), 11.0),
    (v2(24.0, 104.0), 11.5),
    (v2(25.0, 153.6), 11.0),
    (v2(-33.5, 168.2), 12.5),
    (REDONDEL.0, 9.5),
    (v2(-164.6, -2.6), 11.5),
    (v2(-126.0, 181.5), 12.0),
    (v2(212.0, 118.0), 14.0),
    (v2(43.6, 158.8), 12.0),
];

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

/// Un punto del parqueo del parque principal, medido desde donde se acaba la calle norte: `s` metros hacia adelante y `t`
/// hacia el sur.
pub fn del_parqueo(s: f32, t: f32) -> V2 {
    let c = &CALLES[4];
    c.b + c.u() * s + c.u().perp() * t
}

/// Radio con que se redondean las esquinas de las manzanas.
pub const ESQUINA: f32 = 6.5;

/// Distancia al borde de la calzada interior más cercana: negativa dentro de la calle.
pub fn dist_calle(p: V2) -> f32 {
    let d = calles().fold(1e6, |d, s| smin(d, s.dist(p), ESQUINA));
    smin(d, dist_seg(p, BOCA.0, BOCA.1) - BOCA.2, ESQUINA)
}

/// La orilla de la calzada alrededor de un punto: solo toma en cuenta las calles que alcanzan a tocarla, para no
/// recorrerlas todas en cada paso.
pub struct Orilla {
    cerca: Vec<Tramo>,
    boca: bool,
}

impl Orilla {
    /// Sirve hasta unos seis metros alrededor de `p`.
    pub fn cerca(p: V2) -> Orilla {
        let alcance = 8.0 + ESQUINA;
        Orilla { cerca: calles().filter(|s| s.dist(p) < alcance).copied().collect(), boca: dist_seg(p, BOCA.0, BOCA.1) - BOCA.2 < alcance }
    }
    fn calzada(&self, p: V2) -> f32 {
        let d = self.cerca.iter().fold(1e6, |d, s| smin(d, s.dist(p), ESQUINA));
        if self.boca { smin(d, dist_seg(p, BOCA.0, BOCA.1) - BOCA.2, ESQUINA) } else { d }
    }
    /// Cuánto crece la distancia por metro. En las esquinas redondeadas crece más despacio.
    fn crece(&self, p: V2) -> V2 {
        let (e, d) = (0.05, |p: V2| self.calzada(p));
        v2(d(p + v2(e, 0.0)) - d(p - v2(e, 0.0)), d(p + v2(0.0, e)) - d(p - v2(0.0, e))) / (2.0 * e)
    }
    /// Distancia a la orilla en metros reales, también en las esquinas. Con ésta se dibujan el bordillo, la franja verde
    /// y la acera (`mapa.frag` hace la misma cuenta), así miden lo mismo en todas partes.
    pub fn dist(&self, p: V2) -> f32 {
        self.calzada(p) / self.crece(p).len().max(0.15)
    }
    /// Desde un punto de la orilla y su dirección hacia la acera, el punto que queda a `d` metros de la calzada.
    pub fn desde(&self, (p, n): (V2, V2), d: f32) -> V2 {
        (0..2).fold(p + n * d, |q, _| q + n * (d - self.dist(q)))
    }
    /// Recorre la orilla `largo` metros desde `p` (hacia atrás si es negativo). Mirando a la acera, avanza hacia la
    /// derecha. Devuelve cada punto con la dirección en que queda la acera.
    fn sigue(&self, p: V2, largo: f32, n: usize) -> Vec<(V2, V2)> {
        let acomoda = |mut p: V2| {
            let mut g = V2::default();
            for _ in 0..3 {
                g = self.crece(p);
                p -= g.norm() * (self.calzada(p) / g.len().max(0.15));
            }
            (p, g.norm())
        };
        let mut v = vec![acomoda(p)];
        for _ in 0..n {
            let (p, s) = *v.last().unwrap();
            v.push(acomoda(p + s.perp() * (largo / n as f32)));
        }
        v
    }
}

pub fn dist_via(p: V2) -> f32 {
    VIAS.iter().fold(1e6, |d, s| d.min(dist_seg(p, s.a, s.b) - s.m))
}

/// Los senderos redondos, con su medio ancho, y la plaza, que va llena (medio ancho 0).
pub const REDONDOS: [(V2, f32, f32); 3] = [(CIRCULO, CIRCULO_R, 1.05), (ANILLO.0, ANILLO.1, 0.9), (PLAZA, PLAZA_R, 0.0)];

/// Distancia al borde del anillo o la plaza más cercana, y cuánto se redondea la esquina donde un sendero llega a él.
fn dist_redondos(p: V2) -> (f32, f32) {
    let d = |(c, r, m): (V2, f32, f32)| {
        let e = (p - c).len() - r;
        if m > 0.0 { (e.abs() - m, 1.6) } else { (e, 0.7) }
    };
    REDONDOS.map(d).into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

/// Distancia al borde de los senderos de los parques: negativa sobre el concreto.
pub fn dist_sendero(p: V2) -> f32 {
    let (r, k) = dist_redondos(p);
    smin(senderos().iter().fold(60.0f32, |d, s| d.min(s.dist(p))), r, k)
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

/// Dirección que mira de la plaza hacia el árbol.
pub fn eje_gradas() -> V2 {
    (ARBOL - PLAZA).norm()
}

/// Altura del suelo. Casi todo es plano: sube la colina de las gradas y del árbol grande, y el césped del parque del
/// norte sube hacia el muro. `cesped.glsl` hace la misma cuenta.
pub fn altura(p: V2) -> f32 {
    colina(p).max(talud(p))
}

/// La colina: sube de la plaza al árbol en terrazas, una detrás de cada grada, y se pierde hacia los lados.
fn colina(p: V2) -> f32 {
    let (r, a) = en_gradas(p);
    if r > 46.0 {
        return 0.0;
    }
    let a = a.abs();
    let [f0, f1, f2] = [0, 1, 2].map(|i: usize| GRADAS[i].frente(a.min(1.6)));
    let [h0, h1, h2] = [GRADAS[0].h - 0.07, GRADAS[1].h - 0.07, GRADAS[2].h - ESPALDA];
    let h = h0 * suave(f0 + 0.1, f1 - 0.1, r)
        + (h1 - h0) * suave(f1 + 0.3, f2 - 0.1, r)
        + (h2 - h1) * suave(f2 + 0.3, f2 + HUELLA + 0.2, r)
        + 0.24 * suave(f2 + 1.6, 22.0, r);
    let lados = 1.0 - suave(1.12, 2.1, a);
    let lejos = (1.0 - suave(11.0, 27.0, (p - (ARBOL - eje_gradas() * 4.0)).len())).max(1.0 - suave(14.0, 24.0, r));
    h * lados * lejos
}

/// El césped del parque del norte, entre la acera y el muro.
fn talud(p: V2) -> f32 {
    if p.x < -148.0 || p.x > -54.0 || p.y > -180.0 {
        return 0.0;
    }
    let s = &CALLES[4];
    let d = (p - s.a).cruz(s.u()) - s.m - ACERA;
    // Del otro lado del muro vuelve a bajar.
    0.85 * suave(0.6, 9.0, d) * (1.0 - suave(11.5, 15.5, d)) * suave(-147.0, -128.0, p.x) * (1.0 - suave(-70.0, -56.0, p.x))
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
pub fn parcelas() -> &'static [Parcela] {
    static P: LazyLock<Vec<Parcela>> = LazyLock::new(reparte);
    &P
}

fn reparte() -> Vec<Parcela> {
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
                    // De lo más rápido de revisar a lo más lento.
                    let libre = p.puntos(-0.3).iter().all(|q| dentro(*q, &CONTORNO))
                        && !v.iter().any(|o| o.choca(&p))
                        && p.puntos(0.0).iter().all(|q| !en_parque(*q))
                        && p.puntos(0.0).iter().all(|q| dist_calle(*q) > ACERA - 0.35);
                    libre.then_some(p)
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
            // Las calles que no llegan a otra llevan el último poste en la punta: junto al corte, o poco antes del portón.
            let mut t = match (i, j) {
                (3, _) => (largo - 10.5).rem_euclid(paso),
                (4, _) => (largo - 0.45).rem_euclid(paso),
                // Del lado este de la avenida, el último queda en la esquina del parque.
                (1, 0) => 91.5f32.rem_euclid(paso),
                _ => paso * (0.5 + 0.25 * j as f32),
            };
            while t < largo {
                let p = s.a + u * t + n * (s.m + 0.65);
                let d = dist_calle(p);
                if d > 0.35 && d < 1.1 && v.iter().all(|o| (o.p - p).len() > 17.0) && (p - PORTICO).len() > 16.0 && (p - REDONDEL.0).len() > 9.0 {
                    v.push(Poste { p, hacia: -n, linea: if i < 2 { j } else { i } });
                }
                t += paso;
            }
        }
    }
    // El de la esquina del redondel, del otro lado de la calle que llega.
    let s = &CALLES[13];
    let n = -s.u().perp();
    v.push(Poste { p: s.a + s.u() * 146.0 + n * (s.m + 0.65), hacia: -n, linea: CALLES.len() });
    v
}

/// Reflectores altos de las áreas comunes.
pub fn faroles() -> Vec<V2> {
    vec![v2(209.6, -37.6), v2(194.6, -53.2), v2(171.4, -94.0), v2(145.3, -96.9), v2(227.4, -56.0), v2(241.0, -89.0), v2(138.4, -51.6), v2(-124.6, -217.4)]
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

/// Medio ancho de una rampa de acera y cuánto se pinta de amarillo el bordillo a cada lado.
pub const RAMPA_M: f32 = 0.75;
pub const RAMPA_LADO: f32 = 1.0;

/// Rampas de acera: dos en cada esquina, una por cada calle que se cruza. Cada una es un pedazo de la orilla de la
/// calzada, punto por punto, con la dirección en que queda la acera. La rampa azul va al centro del pedazo.
pub fn rampas() -> Vec<Vec<(V2, V2)>> {
    let mut v: Vec<Vec<(V2, V2)>> = Vec::new();
    let mut puntas: Vec<V2> = Vec::new();
    for (i, s) in CALLES.iter().enumerate().skip(3) {
        for punta in 0..2 {
            // En las curvas no hay cruce de peatones.
            let Some(Encuentro { p: c, n, .. }) = encuentro(i, punta).filter(|e| !e.curva) else { continue };
            let u = if punta == 0 { s.u() } else { -s.u() };
            for lado in [-1.0f32, 1.0] {
                // De donde se cortan las dos orillas, hacia adentro de la manzana, hasta salir de la calzada.
                let l = u.perp() * lado;
                let e = s.a + l * s.m;
                let cruce = e + u * ((c - e).dot(n) / u.dot(n));
                let d = (n + l).norm();
                let Some(p) = (0..120).map(|k| cruce + d * (k as f32 * 0.1)).find(|p| dist_calle(*p) > 0.0) else { continue };
                if !dentro(p, &CONTORNO) || puntas.iter().any(|q| (*q - p).len() < 3.0) {
                    continue;
                }
                puntas.push(p);
                let o = Orilla::cerca(p);
                for giro in [-1.0f32, 1.0] {
                    let centro = o.sigue(p, 1.75 * giro, 6).last().unwrap().0;
                    let ini = o.sigue(centro, -(RAMPA_M + RAMPA_LADO), 6).last().unwrap().0;
                    v.push(o.sigue(ini, 2.0 * (RAMPA_M + RAMPA_LADO), 14));
                }
            }
        }
    }
    v
}

/// Tapas redondas de registro al centro de las calles: lugar y rumbo de la calle.
pub fn registros() -> Vec<(V2, V2)> {
    let mut v: Vec<(V2, V2)> = vec![(CALLES[4].b - CALLES[4].u() * 3.1, CALLES[4].u())];
    for s in &CALLES[3..] {
        let n = (s.largo() / 75.0).round().max(1.0) as usize;
        for k in 0..n {
            let p = s.a.lerp(s.b, (k as f32 + 0.5) / n as f32);
            if v.iter().all(|(q, _)| (*q - p).len() > 30.0) && (p - REDONDEL.0).len() > 12.0 {
                v.push((p, s.u()));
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
        assert!(este >= 7 && sureste >= 6 && suroeste >= 8, "{este} {sureste} {suroeste}");
        // Ninguna toca el muro, y todas dejan lugar para la casa.
        assert!(v.iter().all(|p| dist_poli(p.centro, &CONTORNO) < -6.5 && p.corto() > 0.64));
    }

    #[test]
    fn el_parque_queda_libre_y_los_senderos_dentro() {
        for p in [ARBOL, PLAZA, CIRCULO, KIOSCO, PABELLON, JARDINERA] {
            assert!(en_parque(p), "{p:?}");
            assert!(dist_calle(p) > 8.0);
        }
        assert!(dist_sendero(PLAZA) < 0.0);
        assert!(dist_sendero(CIRCULO) > 5.0);
        assert!(dist_sendero(CIRCULO + v2(CIRCULO_R, 0.0)) < 0.0);
        // Los senderos van de la acera hacia adentro: no pisan la calle ni salen de los parques.
        for s in senderos() {
            for i in 0..=(s.largo() * 4.0) as usize {
                let p = s.en(i as f32 * 0.25).0;
                let d = Orilla::cerca(p).dist(p);
                assert!(d > FRANJA + 0.7, "{p:?} a {d}");
                assert!(dentro(p, &CONTORNO));
            }
        }
        // El baño queda al norte del kiosco grande, sin tocarlo.
        let b = PABELLON + v2(BANO.0.x, BANO.0.y).y(0.0).gira_y(PABELLON_GIRO).xz();
        assert!(b.y < PABELLON.y - 3.0 && b.x > PABELLON.x, "{b:?}");
        assert!(BANO.0.y + BANO.1.y < -PABELLON_M.y - 1.0);
        assert!((en_pabellon(b) - BANO.0).len() < 1e-3);
    }

    /// Los senderos miden lo mismo de punta a punta, doblan sin quiebres, salen derechos de la acera y sus puntas quedan
    /// tapadas.
    #[test]
    fn los_senderos_van_parejos() {
        let mut medidos = 0;
        for (i, s) in senderos().iter().enumerate() {
            let (a, b) = s.visto;
            println!("sendero {i}: {:.1} m, {} piezas, {} losas de {:.2} m", b - a, s.piezas.len(), s.losas(), (b - a) / s.losas());
            assert!(s.piezas.iter().all(|z| z.r == 0.0 || z.r.abs() > 2.5), "el sendero {i} dobla muy cerrado");
            for w in s.piezas.windows(2) {
                let ((p, u), (q, v)) = (w[0].en(w[0].largo()), w[1].en(0.0));
                assert!((p - q).len() < 0.01 && u.dot(v) > 0.9998, "el sendero {i} se quiebra en {p:?}");
            }
            // El borde, cada diez centímetros, lejos de donde se junta con un anillo o una plaza.
            for k in 0..=((b - a) * 10.0) as usize {
                let (p, u) = s.en(a + k as f32 * 0.1);
                if dist_redondos(p).0 < 3.0 {
                    continue;
                }
                for lado in [-1.0f32, 1.0] {
                    let d = dist_sendero(p + u.perp() * (lado * s.m));
                    assert!(d.abs() < 0.01, "el sendero {i} mide {d} m de más en {p:?}");
                    medidos += 1;
                }
            }
            for (punta, tapa) in [(0.0, a), (s.largo(), s.largo() - b)] {
                assert!((0.4..1.3).contains(&tapa), "la punta del sendero {i} tiene {tapa} m tapados");
                let (p, u) = s.en(punta);
                if dist_calle(p) < ACERA {
                    let n = Orilla::cerca(p).crece(p).norm();
                    assert!(u.dot(n).abs() > 0.985, "el sendero {i} sale torcido de la acera en {p:?}");
                }
            }
        }
        assert!(medidos > 4000, "{medidos}");
        // Los que salen de una esquina quedan de frente a su rampa.
        for i in [0, 5, 7] {
            let (p, u) = senderos()[i].en(0.0);
            let d = rampas().iter().map(|r| (p - r[r.len() / 2].0).cruz(u).abs() + (p - r[r.len() / 2].0).len()).fold(9.0, f32::min);
            assert!((d - (ACERA - DEBAJO)).abs() < 0.02, "el sendero {i} no llega a la rampa: {d}");
        }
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
                let sale = (p - SALIDA.1).len() < 10.0;
                assert!(sale || dist_poli(p, &CONTORNO) < -s.m - 1.5, "la calle se acerca demasiado al muro en {p:?}");
            }
        }
    }

    #[test]
    fn la_colina_sube_hacia_el_arbol() {
        assert_eq!(altura(v2(0.0, 0.0)), 0.0);
        assert!(altura(PLAZA) < 0.05);
        let h = altura(ARBOL);
        assert!((0.9..1.4).contains(&h), "altura en el árbol: {h}");
        // Sin escalones fuera de las gradas.
        for i in 0..4000 {
            let p = ARBOL + v2((i % 80) as f32 - 40.0, (i / 80) as f32 * 1.6 - 40.0);
            if ((p - PLAZA).len() - 12.0).abs() < 4.5 {
                continue;
            }
            assert!((altura(p) - altura(p + v2(0.2, 0.1))).abs() < 0.12, "{p:?}");
        }
        // Detrás de la última grada el suelo queda un poco más abajo que el asiento.
        let atras = altura(de_gradas(GRADAS[2].frente(0.0) + HUELLA + 0.3, 0.0));
        assert!((0.2..0.4).contains(&(GRADAS[2].h - atras)), "{atras}");
    }

    /// Entre una grada y la otra se puede uno sentar: el césped queda a la altura del asiento, no en un hueco.
    #[test]
    fn entre_las_gradas_tambien_se_sienta() {
        let mut anchos = Vec::new();
        for i in 0..2 {
            let (g, arriba) = (&GRADAS[i], &GRADAS[i + 1]);
            assert!((arriba.frente(0.0) - g.frente(0.0) - HUELLA).abs() < 1e-3, "al centro se tocan");
            for s in [-1.0f32, 1.0] {
                let a = (g.ang - 0.18) * s;
                let (r0, r1) = (g.frente(a.abs()) + HUELLA, arriba.frente(a.abs()));
                anchos.push(r1 - r0);
                let y = asiento(de_gradas((r0 + r1) * 0.5, a)).expect("debe ser parte de las gradas");
                assert!((g.h - y) < 0.06 && g.h > y, "césped a {y}, asiento a {}", g.h);
            }
        }
        assert!(anchos.iter().all(|a| *a > 0.28), "{anchos:?}");
        // Las puntas no llegan al sendero que entra a la plaza.
        for g in &GRADAS {
            for s in [-1.0f32, 1.0] {
                for d in [0.0, HUELLA] {
                    let p = de_gradas(g.frente(g.ang) + d, g.ang * s);
                    assert!(dist_sendero(p) > 0.3, "{p:?} a {}", dist_sendero(p));
                }
            }
        }
    }

    #[test]
    fn el_cesped_del_norte_sube_hacia_el_muro() {
        let s = &CALLES[4];
        let n = -s.u().perp();
        let p = |d: f32| s.a + s.u() * 30.0 + n * (s.m + ACERA + d);
        assert!(altura(p(0.2)) < 0.02 && altura(p(8.0)) > 0.6);
        assert_eq!(altura(s.a + s.u() * 30.0), 0.0);
        assert_eq!(altura(p(16.0)), 0.0);
    }

    #[test]
    fn postes_y_senales_fuera_de_la_calzada() {
        let v = postes();
        println!("postes {} rampas {} altos {}", v.len(), rampas().len(), altos().len());
        assert!((40..=110).contains(&v.len()), "postes: {}", v.len());
        assert!(v.iter().all(|p| dist_calle(p.p) > 0.3));
        assert!((12..=40).contains(&altos().len()));
        assert!(altos().iter().all(|(p, _)| dist_calle(*p) > 0.3));
        // Nada estorba alrededor del árbol del redondel.
        assert!(v.iter().map(|p| p.p).chain(altos().iter().map(|a| a.0)).all(|p| (p - REDONDEL.0).len() > BOCA.2));
    }

    /// Las rampas siguen la orilla de la calzada, curva o recta, y miran a la acera.
    #[test]
    fn las_rampas_siguen_el_bordillo() {
        let v = rampas();
        assert!((60..=100).contains(&v.len()), "rampas: {}", v.len());
        for r in &v {
            let o = Orilla::cerca(r[0].0);
            let largo: f32 = r.windows(2).map(|w| (w[1].0 - w[0].0).len()).sum();
            assert!((largo - 2.0 * (RAMPA_M + RAMPA_LADO)).abs() < 0.12, "rampa de {largo} m");
            for (p, n) in r {
                assert!(o.dist(*p).abs() < 0.01 && dist_calle(*p).abs() < 0.01, "{p:?} a {} de la orilla", o.dist(*p));
                // Lo pintado del bordillo tiene su mismo ancho, y queda del lado de la acera.
                let q = o.desde((*p, *n), BORDILLO);
                assert!((o.dist(q) - BORDILLO).abs() < 0.01 && (q - *p).dot(*n) > 0.24 && (q - *p).len() < 0.42, "{p:?} {q:?}");
            }
        }
        // No se enciman.
        for (i, a) in v.iter().enumerate() {
            for b in &v[i + 1..] {
                let (p, q) = (a[a.len() / 2].0, b[b.len() / 2].0);
                assert!((p - q).len() > 2.0 * RAMPA_M + 0.5, "dos rampas juntas en {p:?}");
            }
        }
    }

    /// Cada calle que llega a otra termina en la orilla de ésta; las curvas parten la esquina por la mitad.
    #[test]
    fn los_cruces_tienen_una_sola_union() {
        let (mut cruces, mut curvas) = (0, 0);
        for (i, s) in CALLES.iter().enumerate() {
            for punta in 0..2 {
                let Some(e) = encuentro(i, punta) else { continue };
                // La mitad de la calle queda del lado de la normal.
                assert!((s.a.lerp(s.b, 0.5) - e.p).dot(e.n) > 5.0);
                if e.curva {
                    curvas += 1;
                } else {
                    cruces += 1;
                    let u = if punta == 0 { s.u() } else { -s.u() };
                    let eje = s.a + u * ((e.p - s.a).dot(e.n) / u.dot(e.n));
                    assert!(CALLES.iter().any(|o| o.rango < s.rango && o.dist(eje).abs() < 0.9), "la calle {i} no llega a una orilla: {eje:?}");
                }
            }
        }
        assert_eq!((cruces, curvas), (22, 6));
    }

    /// El árbol queda en medio de la boca de la calle, con pavimento por los cuatro lados.
    #[test]
    fn se_le_da_la_vuelta_al_redondel() {
        let (c, r) = REDONDEL;
        for i in 0..72 {
            let a = i as f32 / 72.0 * TAU;
            let d = v2(a.cos(), a.sin());
            let paso = (0..200).map(|k| k as f32 * 0.05).find(|k| dist_calle(c + d * (r + k)) > 0.0).unwrap_or(10.0);
            assert!(paso > 2.6, "hacia {a:.2} solo quedan {paso} m");
        }
        assert_eq!(ARBOLES[4].0, c);
    }

    /// La salida secundaria cierra de bordillo a bordillo, y la calle llega recta hasta ella.
    #[test]
    fn la_salida_queda_al_final_de_la_calle() {
        let (lado, c, m) = SALIDA;
        let (a, b) = (CONTORNO[lado], CONTORNO[lado + 1]);
        assert!(dist_seg(c, a, b) < 0.05 && (c - a).len() > m && (c - b).len() > m);
        let u = (b - a).norm();
        for s in [-1.0f32, 1.0] {
            let d = dist_calle(c + u * (s * m));
            assert!(d.abs() < 0.2, "el pilar queda a {d} del bordillo");
            assert!(dist_calle(c + u * (s * (m - 0.5))) < -0.3);
        }
        // Las calles de corte recto no llevan acera en la punta.
        for s in CALLES.iter().filter(|s| s.corte) {
            assert!((s.dist(s.b + s.u() * 2.0) - 2.0).abs() < 1e-3);
            assert!(s.dist(s.b - s.u() * 0.3) < -3.0);
        }
    }
}
